import { useFileInfo } from "../../hooks/use-file-info";
import type {
  AuthCredentials,
  DownloadCategory,
  DownloadItem,
  ProbeInfo,
} from "../../types/download";
import { formatBytes } from "../../utils/format-bytes";
import { Button } from "../ui/button";
import { Checkbox } from "../ui/checkbox";
import { Dialog } from "../ui/dialog";
import { TextField } from "../ui/text-field";

const CATEGORY_OPTIONS: { value: DownloadCategory; label: string }[] = [
  { value: "compressed", label: "Compressed" },
  { value: "documents", label: "Documents" },
  { value: "music", label: "Music" },
  { value: "programs", label: "Programs" },
  { value: "video", label: "Video" },
  { value: "general", label: "General" },
];

interface FileInfoDialogProps {
  probe: ProbeInfo;
  auth: AuthCredentials | null;
  categoryPaths: Record<DownloadCategory, string>;
  onClose: () => void;
  onCreated: (item: DownloadItem, startedImmediately: boolean) => void;
}

export function FileInfoDialog({
  probe,
  auth,
  categoryPaths,
  onClose,
  onCreated,
}: FileInfoDialogProps) {
  const {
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
  } = useFileInfo(probe, auth, categoryPaths);

  const categoryLabel =
    CATEGORY_OPTIONS.find((opt) => opt.value === category)?.label ?? "General";

  async function handleAction(startImmediately: boolean) {
    const created = await submit(startImmediately);
    if (created) {
      onCreated(created, startImmediately);
    }
  }

  return (
    <Dialog title="Download File Info" width={586} onClose={onClose}>
      <div className="file-info-grid">
        <label className="file-info-label">URL</label>
        <TextField value={probe.url} readOnly className="file-info-wide" />

        <label className="file-info-label" htmlFor="idm-file-category">
          Category
        </label>
        <div className="file-info-category-row">
          <select
            id="idm-file-category"
            className="idm-select"
            value={category}
            onChange={(e) => handleCategoryChange(e.target.value as DownloadCategory)}
            disabled={isSubmitting}
          >
            {CATEGORY_OPTIONS.map((opt) => (
              <option key={opt.value} value={opt.value}>
                {opt.label}
              </option>
            ))}
          </select>
        </div>

        <label className="file-info-label" htmlFor="idm-file-save-as">
          Save As
        </label>
        <div className="file-info-save-row">
          <TextField
            id="idm-file-save-as"
            value={savePath}
            onChange={(e) => setSavePath(e.target.value)}
            disabled={isSubmitting}
          />
          <Button
            onClick={() => {
              void browseSavePath();
            }}
            disabled={isSubmitting}
            className="file-info-browse-btn"
            title="Browse save location"
          >
            ...
          </Button>
        </div>

        <span />
        <fieldset className="idm-fieldset file-info-remember">
          <legend className="idm-legend">
            <Checkbox
              label={`Remember this path for "${categoryLabel}" category`}
              checked={rememberPath}
              onChange={(e) => setRememberPath(e.target.checked)}
              disabled={isSubmitting}
            />
          </legend>
          <TextField
            value={currentDir}
            readOnly
            disabled
            className="file-info-dir-preview"
          />
        </fieldset>

        <label className="file-info-label" htmlFor="idm-file-description">
          Description
        </label>
        <TextField
          id="idm-file-description"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          disabled={isSubmitting}
        />

        <span className="file-info-label">Server</span>
        <div className="file-info-server-meta">
          <span>
            {probe.serverHost} · {probe.latencyMs} ms
          </span>
          <span>
            Size: {formatBytes(probe.totalBytes)} ·{" "}
            {probe.resumable ? "Resume supported" : "Single stream"}
          </span>
        </div>

        {error && (
          <>
            <span />
            <div className="idm-inline-error">{error}</div>
          </>
        )}

        <span />
        <div className="file-info-actions">
          <Button
            onClick={() => {
              void handleAction(false);
            }}
            disabled={isSubmitting}
            className="file-info-later-btn"
          >
            Download Later
          </Button>
          <Button
            variant="primary"
            onClick={() => {
              void handleAction(true);
            }}
            disabled={isSubmitting}
            className="file-info-start-btn"
          >
            Start Download
          </Button>
          <Button onClick={onClose} disabled={isSubmitting} className="file-info-cancel-btn">
            Cancel
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
