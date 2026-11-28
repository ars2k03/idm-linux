import { useProgress } from "../../hooks/use-progress";
import type { DownloadItem, DownloadStatus } from "../../types/download";
import { formatBytes } from "../../utils/format-bytes";
import { formatEta } from "../../utils/format-eta";
import { formatSpeed } from "../../utils/format-speed";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { ProgressBar } from "../ui/progress-bar";
import { SegmentChart } from "./segment-chart";

function statusLabel(status: DownloadStatus): string {
  switch (status) {
    case "queued":
      return "Queued";
    case "probing":
      return "Connecting...";
    case "downloading":
      return "Downloading...";
    case "paused":
      return "Paused";
    case "stopped":
      return "Stopped";
    case "assembling":
      return "Rebuilding file...";
    case "completed":
      return "Complete";
    case "failed":
      return "Error";
  }
}

interface ProgressDialogProps {
  download: DownloadItem;
  onClose: () => void;
}

export function ProgressDialog({ download, onClose }: ProgressDialogProps) {
  const {
    showDetails,
    setShowDetails,
    isBusy,
    isActive,
    togglePauseResume,
    cancelDownload,
  } = useProgress(download);

  const percent =
    download.totalBytes && download.totalBytes > 0
      ? Math.min(100, (download.downloadedBytes / download.totalBytes) * 100)
      : download.status === "completed"
        ? 100
        : 0;

  const roundedPercent = Math.round(percent);
  const etaText = formatEta(download.etaSeconds);

  async function handleCancelClick() {
    await cancelDownload();
    onClose();
  }

  return (
    <Dialog
      title={
        download.totalBytes
          ? `${roundedPercent}% ${download.fileName}`
          : "Download Progress"
      }
      width={520}
      onClose={onClose}
      onMinimize={onClose}
    >
      <div className="progress-dialog-body">
        <div className="progress-file-row">
          <span className="progress-label">File name:</span>
          <span className="progress-filename" title={download.savePath}>
            {download.fileName}
          </span>
        </div>

        <div className="progress-stats-grid">
          <span className="progress-label">File size:</span>
          <span>{formatBytes(download.totalBytes)}</span>
          <span className="progress-label">Downloaded:</span>
          <span>
            {formatBytes(download.downloadedBytes)}
            {download.totalBytes ? ` (${roundedPercent}%)` : ""}
          </span>

          <span className="progress-label">Transfer rate:</span>
          <span>{formatSpeed(download.speedBps)}</span>
          <span className="progress-label">Time left:</span>
          <span>{etaText || "--"}</span>

          <span className="progress-label">Status:</span>
          <span className={download.status === "failed" ? "idm-text-error" : ""}>
            {statusLabel(download.status)}
          </span>
          <span className="progress-label">Resume is possible:</span>
          <span className={download.resumable ? "idm-text-yes" : "idm-text-no"}>
            {download.resumable ? "Yes" : "No"}
          </span>
        </div>

        <div className="progress-bar-row">
          <span className="progress-label">Progress:</span>
          <div className="progress-bar-wrap">
            <ProgressBar
              percent={percent}
              label={
                download.totalBytes
                  ? `${roundedPercent}%`
                  : formatBytes(download.downloadedBytes)
              }
            />
          </div>
        </div>

        {download.errorMessage && (
          <div className="idm-inline-error">{download.errorMessage}</div>
        )}

        <div className="progress-section-title">
          Start position and progress of each connection
        </div>

        <SegmentChart
          segments={download.segments}
          totalBytes={download.totalBytes}
          downloadedBytes={download.downloadedBytes}
        />

        {showDetails && (
          <div className="connections-table-wrap">
            <table className="connections-table">
              <thead>
                <tr>
                  <th style={{ width: 32 }}>#</th>
                  <th style={{ width: 110 }}>Downloaded</th>
                  <th>Info</th>
                </tr>
              </thead>
              <tbody>
                {download.segments.length === 0 ? (
                  <tr>
                    <td>1</td>
                    <td>0 B</td>
                    <td>Waiting...</td>
                  </tr>
                ) : (
                  download.segments.map((seg) => (
                    <tr key={seg.index}>
                      <td>{seg.index}</td>
                      <td>{formatBytes(seg.downloaded)}</td>
                      <td>{seg.info}</td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        )}

        <div className="progress-footer">
          <div className="progress-footer-buttons">
            <Button
              onClick={() => {
                void togglePauseResume();
              }}
              disabled={isBusy || download.status === "completed"}
              className="progress-footer-btn"
            >
              {isActive ? "Pause" : "Resume"}
            </Button>
            <Button
              onClick={() => {
                void handleCancelClick();
              }}
              disabled={isBusy}
              className="progress-footer-btn"
            >
              Cancel
            </Button>
          </div>
          <button
            type="button"
            className="idm-link-btn"
            onClick={() => setShowDetails((v) => !v)}
          >
            {showDetails ? "<< Hide details" : "Show details >>"}
          </button>
        </div>
      </div>
    </Dialog>
  );
}
