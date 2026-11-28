import type { MouseEvent } from "react";
import type { DownloadItem } from "../../types/download";
import { formatBytes } from "../../utils/format-bytes";
import { formatEta } from "../../utils/format-eta";
import { formatSpeed } from "../../utils/format-speed";

interface DownloadRowProps {
  item: DownloadItem;
  selected: boolean;
  onSelect: () => void;
  onDoubleClick: () => void;
  onContextMenu: (e: MouseEvent<HTMLTableRowElement>) => void;
}

function formatStatusCell(item: DownloadItem): string {
  const pct =
    item.totalBytes && item.totalBytes > 0
      ? Math.min(100, Math.round((item.downloadedBytes / item.totalBytes) * 100))
      : null;

  switch (item.status) {
    case "queued":
      return "Queued";
    case "probing":
      return "Connecting...";
    case "downloading":
      return pct !== null ? `${pct}%` : formatBytes(item.downloadedBytes);
    case "paused":
      return pct !== null ? `Paused (${pct}%)` : "Paused";
    case "stopped":
      return pct !== null ? `Stopped (${pct}%)` : "Stopped";
    case "assembling":
      return "Rebuilding...";
    case "completed":
      return "Complete";
    case "failed":
      return "Error";
  }
}

export function DownloadRow({
  item,
  selected,
  onSelect,
  onDoubleClick,
  onContextMenu,
}: DownloadRowProps) {
  const isDownloading = item.status === "downloading";
  const timeLeft = isDownloading ? formatEta(item.etaSeconds) : "";
  const transferRate = isDownloading ? formatSpeed(item.speedBps) : "";
  const statusColor =
    item.status === "completed"
      ? "idm-status--done"
      : item.status === "failed"
        ? "idm-status--error"
        : isDownloading
          ? "idm-status--active"
          : "";

  return (
    <tr
      className={`idm-list-row ${selected ? "idm-list-row--selected" : ""}`}
      onClick={onSelect}
      onDoubleClick={onDoubleClick}
      onContextMenu={onContextMenu}
    >
      <td className="idm-cell-name" title={item.savePath}>
        <span className="idm-row-icon" aria-hidden="true">
          {item.status === "completed" ? (
            <svg width="13" height="13" viewBox="0 0 14 14">
              <circle cx="7" cy="7" r="6" fill="none" stroke="#22c55e" strokeWidth="1.4" />
              <path d="M4 7 L6.2 9.2 L10 4.8" fill="none" stroke="#22c55e" strokeWidth="1.5" />
            </svg>
          ) : isDownloading ? (
            <svg width="13" height="13" viewBox="0 0 14 14">
              <circle cx="7" cy="7" r="6" fill="none" stroke="#2563eb" strokeWidth="1.4" />
              <path d="M7 3.5 V9.5 M4.5 7 L7 9.8 L9.5 7" fill="none" stroke="#2563eb" strokeWidth="1.4" />
            </svg>
          ) : (
            <svg width="13" height="13" viewBox="0 0 14 14">
              <rect x="2" y="1" width="10" height="12" fill="#fff" stroke="#666" strokeWidth="1" />
              <line x1="4" y1="5" x2="10" y2="5" stroke="#888" strokeWidth="0.9" />
              <line x1="4" y1="8" x2="9" y2="8" stroke="#888" strokeWidth="0.9" />
            </svg>
          )}
        </span>
        <span className="idm-cell-ellipsis">{item.fileName}</span>
      </td>
      <td>{formatBytes(item.totalBytes)}</td>
      <td className={statusColor}>{formatStatusCell(item)}</td>
      <td>{timeLeft}</td>
      <td>{transferRate}</td>
      <td>{item.lastTryDate}</td>
      <td className="idm-cell-ellipsis" title={item.errorMessage ?? item.description}>
        {item.errorMessage ?? item.description}
      </td>
    </tr>
  );
}
