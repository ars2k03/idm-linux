import { formatBytes } from "../../utils/format-bytes";
import { formatSpeed } from "../../utils/format-speed";

interface StatusBarProps {
  visibleCount: number;
  selectedCount: number;
  totalBytes: number;
  speedBps: number;
}

export function StatusBar({
  visibleCount,
  selectedCount,
  totalBytes,
  speedBps,
}: StatusBarProps) {
  return (
    <footer className="idm-statusbar">
      <span className="idm-status-cell">
        {visibleCount} {visibleCount === 1 ? "download" : "downloads"} · {selectedCount} selected
      </span>
      <span className="idm-status-sep" />
      <span className="idm-status-cell">Total: {formatBytes(totalBytes)}</span>
      <span className="idm-status-sep" />
      <span className="idm-status-cell">Speed: {formatSpeed(speedBps)}</span>
    </footer>
  );
}
