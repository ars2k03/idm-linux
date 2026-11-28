import { useComplete } from "../../hooks/use-complete";
import type { DownloadFinishedEvent } from "../../types/events";
import { formatBytes } from "../../utils/format-bytes";
import { Button } from "../ui/button";
import { Checkbox } from "../ui/checkbox";
import { Dialog } from "../ui/dialog";

interface CompleteDialogProps {
  finished: DownloadFinishedEvent;
  onClose: () => void;
}

export function CompleteDialog({ finished, onClose }: CompleteDialogProps) {
  const {
    dontShowAgain,
    toggleDontShowAgain,
    error,
    handleOpenFile,
    handleOpenFolder,
  } = useComplete(finished.savePath);

  return (
    <Dialog title="Download complete" width={471} onClose={onClose}>
      <div className="complete-body">
        <div className="complete-header">
          <svg width="42" height="42" viewBox="0 0 42 42" aria-hidden="true">
            <circle cx="21" cy="21" r="18" fill="none" stroke="#22c55e" strokeWidth="2.5" />
            <path
              d="M11 21 L18 28 L33 11"
              fill="none"
              stroke="#22c55e"
              strokeWidth="2.5"
            />
          </svg>
          <div>
            <div className="complete-title">Download complete</div>
            <div className="complete-subtitle">
              {finished.fileName} · {formatBytes(finished.totalBytes)}
            </div>
          </div>
        </div>

        <div className="complete-meta-grid">
          <span className="complete-label">URL:</span>
          <span className="complete-value" title={finished.url}>
            {finished.url}
          </span>
          <span className="complete-label">Saved to:</span>
          <span className="complete-value" title={finished.savePath}>
            {finished.savePath}
          </span>
        </div>

        {error && <div className="idm-inline-error">{error}</div>}

        <div className="complete-actions">
          <div className="complete-actions-left">
            <Button
              onClick={() => {
                void handleOpenFile().then((ok) => {
                  if (ok) onClose();
                });
              }}
              className="complete-btn-open"
            >
              Open
            </Button>
            <Button
              onClick={() => {
                void handleOpenFolder().then((ok) => {
                  if (ok) onClose();
                });
              }}
              className="complete-btn-folder"
            >
              Open folder
            </Button>
          </div>
          <Button variant="primary" onClick={onClose} className="complete-btn-close">
            Close
          </Button>
        </div>

        <div className="complete-footer">
          <Checkbox
            label="Don't show this dialog again"
            checked={dontShowAgain}
            onChange={(e) => toggleDontShowAgain(e.target.checked)}
          />
        </div>
      </div>
    </Dialog>
  );
}
