import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  DownloadErrorEvent,
  DownloadFinishedEvent,
  DownloadProgressEvent,
  DownloadStatusEvent,
} from "../../types/events";

export function onDownloadProgress(
  handler: (payload: DownloadProgressEvent) => void,
): Promise<UnlistenFn> {
  return listen<DownloadProgressEvent>("download://progress", (event) => {
    handler(event.payload);
  });
}

export function onDownloadStatus(
  handler: (payload: DownloadStatusEvent) => void,
): Promise<UnlistenFn> {
  return listen<DownloadStatusEvent>("download://status", (event) => {
    handler(event.payload);
  });
}

export function onDownloadFinished(
  handler: (payload: DownloadFinishedEvent) => void,
): Promise<UnlistenFn> {
  return listen<DownloadFinishedEvent>("download://finished", (event) => {
    handler(event.payload);
  });
}

export function onDownloadError(
  handler: (payload: DownloadErrorEvent) => void,
): Promise<UnlistenFn> {
  return listen<DownloadErrorEvent>("download://error", (event) => {
    handler(event.payload);
  });
}
