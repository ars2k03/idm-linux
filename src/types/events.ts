import type { DownloadStatus, SegmentState } from "./download";

export interface DownloadProgressEvent {
  id: string;
  downloadedBytes: number;
  totalBytes: number | null;
  speedBps: number;
  etaSeconds: number | null;
  resumable: boolean;
  status: DownloadStatus;
  segments: SegmentState[];
}

export interface DownloadStatusEvent {
  id: string;
  status: DownloadStatus;
  error: string | null;
  lastTryDate: string;
  totalBytes: number | null;
  downloadedBytes: number;
  resumable: boolean;
}

export interface DownloadFinishedEvent {
  id: string;
  fileName: string;
  savePath: string;
  totalBytes: number;
  url: string;
}

export interface DownloadErrorEvent {
  id: string;
  message: string;
}
