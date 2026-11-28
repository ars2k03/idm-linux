export type DownloadCategory =
  | "compressed"
  | "documents"
  | "music"
  | "programs"
  | "video"
  | "general";

export type DownloadStatus =
  | "queued"
  | "probing"
  | "downloading"
  | "paused"
  | "stopped"
  | "assembling"
  | "completed"
  | "failed";

export type SegmentStatus =
  | "pending"
  | "downloading"
  | "paused"
  | "completed"
  | "failed";

export interface SegmentState {
  index: number;
  start: number;
  end: number;
  downloaded: number;
  status: SegmentStatus;
  info: string;
}

export interface AuthCredentials {
  username: string;
  password: string;
}

export interface ProbeInfo {
  url: string;
  finalUrl: string;
  fileName: string;
  suggestedCategory: DownloadCategory;
  suggestedSavePath: string;
  totalBytes: number | null;
  resumable: boolean;
  etag: string | null;
  lastModified: string | null;
  serverHost: string;
  latencyMs: number;
  contentType: string | null;
}

export interface DownloadItem {
  id: string;
  url: string;
  fileName: string;
  savePath: string;
  category: DownloadCategory;
  description: string;
  totalBytes: number | null;
  downloadedBytes: number;
  speedBps: number;
  etaSeconds: number | null;
  status: DownloadStatus;
  resumable: boolean;
  etag: string | null;
  lastModified: string | null;
  lastTryDate: string;
  errorMessage: string | null;
  segments: SegmentState[];
  hasAuth: boolean;
}

export interface AddDownloadInput {
  url: string;
  savePath: string;
  category: DownloadCategory;
  description: string;
  auth: AuthCredentials | null;
  startImmediately: boolean;
  rememberCategoryPath: boolean;
  totalBytes: number | null;
  resumable: boolean | null;
  etag: string | null;
  lastModified: string | null;
  finalUrl: string | null;
}

export type CategoryFilter =
  | "all"
  | DownloadCategory
  | "unfinished"
  | "finished";
