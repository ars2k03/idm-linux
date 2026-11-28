import { useCallback, useEffect, useMemo, useState } from "react";
import {
  getCategoryPaths,
  listDownloads,
  onDownloadError,
  onDownloadFinished,
  onDownloadProgress,
  onDownloadStatus,
  pauseDownload,
  removeCompletedDownloads,
  removeDownload,
  resumeDownload,
  stopAllDownloads,
  stopDownload,
} from "../lib/tauri";
import type {
  AuthCredentials,
  CategoryFilter,
  DownloadCategory,
  DownloadItem,
  ProbeInfo,
} from "../types/download";
import type { DownloadFinishedEvent } from "../types/events";
import { shouldSuppressCompleteDialog } from "./use-complete";

export type SortColumn =
  | "fileName"
  | "size"
  | "status"
  | "timeLeft"
  | "transferRate"
  | "lastTryDate"
  | "description";

export type SortDirection = "asc" | "desc";

const DEFAULT_CATEGORY_PATHS: Record<DownloadCategory, string> = {
  compressed: "",
  documents: "",
  music: "",
  programs: "",
  video: "",
  general: "",
};

export function useDownloads() {
  const [downloads, setDownloads] = useState<DownloadItem[]>([]);
  const [categoryPaths, setCategoryPaths] = useState<Record<DownloadCategory, string>>(
    DEFAULT_CATEGORY_PATHS,
  );
  const [categoryFilter, setCategoryFilter] = useState<CategoryFilter>("all");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [sortColumn, setSortColumn] = useState<SortColumn>("lastTryDate");
  const [sortDirection, setSortDirection] = useState<SortDirection>("desc");

  const [isAddUrlOpen, setIsAddUrlOpen] = useState(false);
  const [pendingProbe, setPendingProbe] = useState<{
    probe: ProbeInfo;
    auth: AuthCredentials | null;
  } | null>(null);
  const [progressDialogId, setProgressDialogId] = useState<string | null>(null);
  const [completeDialogEvent, setCompleteDialogEvent] =
    useState<DownloadFinishedEvent | null>(null);
  const [deleteTargetId, setDeleteTargetId] = useState<string | null>(null);
  const [bannerError, setBannerError] = useState<string | null>(null);

  const refreshAll = useCallback(async () => {
    try {
      const [items, paths] = await Promise.all([listDownloads(), getCategoryPaths()]);
      setDownloads(items);
      setCategoryPaths(paths);
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }, []);

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  useEffect(() => {
    let active = true;
    const unlisteners: Array<() => void> = [];

    async function subscribe() {
      const u1 = await onDownloadProgress((ev) => {
        if (!active) return;
        setDownloads((prev) =>
          prev.map((item) =>
            item.id === ev.id
              ? {
                  ...item,
                  downloadedBytes: ev.downloadedBytes,
                  totalBytes: ev.totalBytes,
                  speedBps: ev.speedBps,
                  etaSeconds: ev.etaSeconds,
                  resumable: ev.resumable,
                  status: ev.status,
                  segments: ev.segments,
                }
              : item,
          ),
        );
      });
      const u2 = await onDownloadStatus((ev) => {
        if (!active) return;
        setDownloads((prev) =>
          prev.map((item) =>
            item.id === ev.id
              ? {
                  ...item,
                  status: ev.status,
                  errorMessage: ev.error,
                  lastTryDate: ev.lastTryDate,
                  totalBytes: ev.totalBytes,
                  downloadedBytes: ev.downloadedBytes,
                  resumable: ev.resumable,
                  speedBps: ev.status === "downloading" ? item.speedBps : 0,
                  etaSeconds:
                    ev.status === "downloading"
                      ? item.etaSeconds
                      : ev.status === "completed"
                        ? 0
                        : null,
                }
              : item,
          ),
        );
      });
      const u3 = await onDownloadFinished((ev) => {
        if (!active) return;
        setProgressDialogId((openId) => (openId === ev.id ? null : openId));
        if (!shouldSuppressCompleteDialog()) {
          setCompleteDialogEvent(ev);
        }
      });
      const u4 = await onDownloadError((ev) => {
        if (!active) return;
        setDownloads((prev) =>
          prev.map((item) =>
            item.id === ev.id
              ? { ...item, status: "failed", errorMessage: ev.message, speedBps: 0 }
              : item,
          ),
        );
      });
      unlisteners.push(u1, u2, u3, u4);
    }

    void subscribe();

    return () => {
      active = false;
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  }, []);

  const filteredDownloads = useMemo(() => {
    const filtered = downloads.filter((item) => {
      if (categoryFilter === "all") return true;
      if (categoryFilter === "unfinished") return item.status !== "completed";
      if (categoryFilter === "finished") return item.status === "completed";
      return item.category === categoryFilter;
    });

    return [...filtered].sort((a, b) => {
      let cmp = 0;
      switch (sortColumn) {
        case "fileName":
          cmp = a.fileName.localeCompare(b.fileName);
          break;
        case "size":
          cmp = (a.totalBytes ?? a.downloadedBytes) - (b.totalBytes ?? b.downloadedBytes);
          break;
        case "status":
          cmp = a.status.localeCompare(b.status);
          break;
        case "timeLeft":
          cmp = (a.etaSeconds ?? Number.MAX_SAFE_INTEGER) - (b.etaSeconds ?? Number.MAX_SAFE_INTEGER);
          break;
        case "transferRate":
          cmp = a.speedBps - b.speedBps;
          break;
        case "lastTryDate":
          cmp = a.lastTryDate.localeCompare(b.lastTryDate);
          break;
        case "description":
          cmp = a.description.localeCompare(b.description);
          break;
      }
      return sortDirection === "asc" ? cmp : -cmp;
    });
  }, [downloads, categoryFilter, sortColumn, sortDirection]);

  const selectedDownload = useMemo(
    () => downloads.find((d) => d.id === selectedId) ?? null,
    [downloads, selectedId],
  );

  const progressDownload = useMemo(
    () => downloads.find((d) => d.id === progressDialogId) ?? null,
    [downloads, progressDialogId],
  );

  const anyActive = useMemo(
    () =>
      downloads.some(
        (d) =>
          d.status === "probing" ||
          d.status === "downloading" ||
          d.status === "assembling",
      ),
    [downloads],
  );

  const anyCompleted = useMemo(
    () => downloads.some((d) => d.status === "completed"),
    [downloads],
  );

  const totalBytesSum = useMemo(
    () =>
      filteredDownloads.reduce(
        (sum, d) => sum + (d.totalBytes ?? d.downloadedBytes),
        0,
      ),
    [filteredDownloads],
  );

  const totalSpeedBps = useMemo(
    () => downloads.reduce((sum, d) => sum + d.speedBps, 0),
    [downloads],
  );

  function toggleSort(column: SortColumn) {
    if (sortColumn === column) {
      setSortDirection((dir) => (dir === "asc" ? "desc" : "asc"));
    } else {
      setSortColumn(column);
      setSortDirection("asc");
    }
  }

  function handleProbed(probe: ProbeInfo, auth: AuthCredentials | null) {
    setIsAddUrlOpen(false);
    setPendingProbe({ probe, auth });
  }

  async function handleCreated(item: DownloadItem, startedImmediately: boolean) {
    setPendingProbe(null);
    setDownloads((prev) => [item, ...prev.filter((x) => x.id !== item.id)]);
    setSelectedId(item.id);
    if (startedImmediately) {
      setProgressDialogId(item.id);
    }
    try {
      const paths = await getCategoryPaths();
      setCategoryPaths(paths);
    } catch {
      return;
    }
  }

  async function handleResumeSelected() {
    if (!selectedDownload) return;
    setBannerError(null);
    try {
      await resumeDownload(selectedDownload.id);
      setProgressDialogId(selectedDownload.id);
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }

  async function handlePauseSelected() {
    if (!selectedDownload) return;
    setBannerError(null);
    try {
      await pauseDownload(selectedDownload.id);
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }

  async function handleStopSelected() {
    if (!selectedDownload) return;
    setBannerError(null);
    try {
      await stopDownload(selectedDownload.id);
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }

  async function handleStopAll() {
    setBannerError(null);
    try {
      await stopAllDownloads();
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }

  async function handleConfirmDelete(deleteFile: boolean) {
    if (!deleteTargetId) return;
    const id = deleteTargetId;
    setDeleteTargetId(null);
    setBannerError(null);
    try {
      await removeDownload(id, deleteFile);
      setDownloads((prev) => prev.filter((d) => d.id !== id));
      if (selectedId === id) setSelectedId(null);
      if (progressDialogId === id) setProgressDialogId(null);
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }

  async function handleDeleteCompleted() {
    setBannerError(null);
    try {
      const removedIds = await removeCompletedDownloads();
      if (removedIds.length > 0) {
        const removedSet = new Set(removedIds);
        setDownloads((prev) => prev.filter((d) => !removedSet.has(d.id)));
        if (selectedId && removedSet.has(selectedId)) {
          setSelectedId(null);
        }
      }
    } catch (err) {
      setBannerError(typeof err === "string" ? err : String(err));
    }
  }

  function handleDoubleClickRow(item: DownloadItem) {
    if (item.status === "completed") {
      setCompleteDialogEvent({
        id: item.id,
        fileName: item.fileName,
        savePath: item.savePath,
        totalBytes: item.totalBytes ?? item.downloadedBytes,
        url: item.url,
      });
    } else {
      setProgressDialogId(item.id);
    }
  }

  return {
    downloads: filteredDownloads,
    allDownloadsCount: downloads.length,
    categoryPaths,
    categoryFilter,
    setCategoryFilter,
    selectedId,
    setSelectedId,
    selectedDownload,
    sortColumn,
    sortDirection,
    toggleSort,
    anyActive,
    anyCompleted,
    totalBytesSum,
    totalSpeedBps,
    isAddUrlOpen,
    setIsAddUrlOpen,
    pendingProbe,
    setPendingProbe,
    progressDownload,
    setProgressDialogId,
    completeDialogEvent,
    setCompleteDialogEvent,
    deleteTargetId,
    setDeleteTargetId,
    bannerError,
    setBannerError,
    handleProbed,
    handleCreated,
    handleResumeSelected,
    handlePauseSelected,
    handleStopSelected,
    handleStopAll,
    handleConfirmDelete,
    handleDeleteCompleted,
    handleDoubleClickRow,
  };
}
