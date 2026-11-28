import { invoke } from "@tauri-apps/api/core";
import type {
  AddDownloadInput,
  AuthCredentials,
  DownloadCategory,
  DownloadItem,
  ProbeInfo,
} from "../../types/download";

export function probeUrl(url: string, auth: AuthCredentials | null): Promise<ProbeInfo> {
  return invoke<ProbeInfo>("probe_url", { url, auth });
}

export function addDownload(input: AddDownloadInput): Promise<DownloadItem> {
  return invoke<DownloadItem>("add_download", { input });
}

export function startDownload(id: string): Promise<DownloadItem> {
  return invoke<DownloadItem>("start_download", { id });
}

export function pauseDownload(id: string): Promise<DownloadItem> {
  return invoke<DownloadItem>("pause_download", { id });
}

export function resumeDownload(id: string): Promise<DownloadItem> {
  return invoke<DownloadItem>("resume_download", { id });
}

export function stopDownload(id: string): Promise<DownloadItem> {
  return invoke<DownloadItem>("stop_download", { id });
}

export function stopAllDownloads(): Promise<void> {
  return invoke<void>("stop_all_downloads");
}

export function removeDownload(id: string, deleteFile: boolean): Promise<void> {
  return invoke<void>("remove_download", { id, deleteFile });
}

export function removeCompletedDownloads(): Promise<string[]> {
  return invoke<string[]>("remove_completed_downloads");
}

export function listDownloads(): Promise<DownloadItem[]> {
  return invoke<DownloadItem[]>("list_downloads");
}

export function getDownload(id: string): Promise<DownloadItem> {
  return invoke<DownloadItem>("get_download", { id });
}

export function getCategoryPaths(): Promise<Record<DownloadCategory, string>> {
  return invoke<Record<DownloadCategory, string>>("get_category_paths");
}

export function pickSavePath(defaultPath: string | null): Promise<string | null> {
  return invoke<string | null>("pick_save_path", { defaultPath });
}

export function openFile(path: string): Promise<void> {
  return invoke<void>("open_file", { path });
}

export function openFolder(path: string): Promise<void> {
  return invoke<void>("open_folder", { path });
}
