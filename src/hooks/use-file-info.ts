import { useMemo, useState } from "react";
import { addDownload, pickSavePath } from "../lib/tauri";
import type {
  AuthCredentials,
  DownloadCategory,
  DownloadItem,
  ProbeInfo,
} from "../types/download";

function splitParentAndName(fullPath: string): { dir: string; name: string } {
  const idx = fullPath.lastIndexOf("/");
  if (idx < 0) {
    return { dir: "/", name: fullPath };
  }
  const dir = idx === 0 ? "/" : fullPath.slice(0, idx);
  const name = fullPath.slice(idx + 1);
  return { dir, name };
}

function joinPath(dir: string, name: string): string {
  const cleanDir = dir.endsWith("/") && dir.length > 1 ? dir.slice(0, -1) : dir;
  return cleanDir === "/" ? `/${name}` : `${cleanDir}/${name}`;
}

export function useFileInfo(
  probe: ProbeInfo,
  auth: AuthCredentials | null,
  categoryPaths: Record<DownloadCategory, string>,
) {
  const [category, setCategory] = useState<DownloadCategory>(probe.suggestedCategory);
  const [savePath, setSavePath] = useState(probe.suggestedSavePath);
  const [rememberPath, setRememberPath] = useState(false);
  const [description, setDescription] = useState("");
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const currentDir = useMemo(() => splitParentAndName(savePath).dir, [savePath]);

  function handleCategoryChange(nextCategory: DownloadCategory) {
    setCategory(nextCategory);
    const targetDir = categoryPaths[nextCategory];
    if (targetDir) {
      const { name } = splitParentAndName(savePath);
      setSavePath(joinPath(targetDir, name || probe.fileName));
    }
  }

  async function browseSavePath() {
    setError(null);
    try {
      const chosen = await pickSavePath(savePath);
      if (chosen) {
        setSavePath(chosen);
      }
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    }
  }

  async function submit(startImmediately: boolean): Promise<DownloadItem | null> {
    if (!savePath.trim()) {
      setError("Save path is required.");
      return null;
    }

    setIsSubmitting(true);
    setError(null);
    try {
      const item = await addDownload({
        url: probe.url,
        savePath: savePath.trim(),
        category,
        description,
        auth,
        startImmediately,
        rememberCategoryPath: rememberPath,
        totalBytes: probe.totalBytes,
        resumable: probe.resumable,
        etag: probe.etag,
        lastModified: probe.lastModified,
        finalUrl: probe.finalUrl,
      });
      return item;
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
      return null;
    } finally {
      setIsSubmitting(false);
    }
  }

  return {
    category,
    handleCategoryChange,
    savePath,
    setSavePath,
    currentDir,
    rememberPath,
    setRememberPath,
    description,
    setDescription,
    isSubmitting,
    error,
    browseSavePath,
    submit,
  };
}
