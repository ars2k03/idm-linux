import { useState } from "react";
import { pauseDownload, resumeDownload, stopDownload } from "../lib/tauri";
import type { DownloadItem } from "../types/download";

export function useProgress(download: DownloadItem) {
  const [showDetails, setShowDetails] = useState(true);
  const [isBusy, setIsBusy] = useState(false);

  const isActive =
    download.status === "probing" ||
    download.status === "downloading" ||
    download.status === "assembling";

  async function togglePauseResume() {
    setIsBusy(true);
    try {
      if (isActive) {
        await pauseDownload(download.id);
      } else if (download.status !== "completed") {
        await resumeDownload(download.id);
      }
    } finally {
      setIsBusy(false);
    }
  }

  async function cancelDownload() {
    setIsBusy(true);
    try {
      if (isActive) {
        await stopDownload(download.id);
      }
    } finally {
      setIsBusy(false);
    }
  }

  return {
    showDetails,
    setShowDetails,
    isBusy,
    isActive,
    togglePauseResume,
    cancelDownload,
  };
}
