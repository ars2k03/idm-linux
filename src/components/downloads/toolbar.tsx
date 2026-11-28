interface ToolbarProps {
  canResume: boolean;
  canStop: boolean;
  canStopAll: boolean;
  canDelete: boolean;
  canDeleteCompleted: boolean;
  onAddUrl: () => void;
  onResume: () => void;
  onStop: () => void;
  onStopAll: () => void;
  onDelete: () => void;
  onDeleteCompleted: () => void;
}

export function Toolbar({
  canResume,
  canStop,
  canStopAll,
  canDelete,
  canDeleteCompleted,
  onAddUrl,
  onResume,
  onStop,
  onStopAll,
  onDelete,
  onDeleteCompleted,
}: ToolbarProps) {
  return (
    <div className="idm-toolbar" role="toolbar" aria-label="Download actions">
      <button type="button" className="idm-tool-btn" onClick={onAddUrl}>
        <svg width="36" height="34" viewBox="0 0 60 44" aria-hidden="true">
          <circle cx="30" cy="22" r="14" fill="none" stroke="#22aa44" strokeWidth="2.2" />
          <line x1="30" y1="14" x2="30" y2="30" stroke="#22aa44" strokeWidth="2.5" />
          <line x1="22" y1="22" x2="38" y2="22" stroke="#22aa44" strokeWidth="2.5" />
        </svg>
        <span>Add URL</span>
      </button>

      <button
        type="button"
        className="idm-tool-btn"
        disabled={!canResume}
        onClick={onResume}
      >
        <svg width="36" height="34" viewBox="0 0 60 44" aria-hidden="true">
          <circle
            cx="30"
            cy="22"
            r="14"
            fill="none"
            stroke={canResume ? "#16a34a" : "#666"}
            strokeWidth="2.2"
          />
          <path d="M25 14 L25 30 L39 22 Z" fill={canResume ? "#16a34a" : "#666"} />
        </svg>
        <span>Resume</span>
      </button>

      <button
        type="button"
        className="idm-tool-btn"
        disabled={!canStop}
        onClick={onStop}
      >
        <svg width="36" height="34" viewBox="0 0 60 44" aria-hidden="true">
          <circle
            cx="30"
            cy="22"
            r="14"
            fill="none"
            stroke={canStop ? "#dc2626" : "#666"}
            strokeWidth="2.2"
          />
          <rect
            x="23"
            y="15"
            width="14"
            height="14"
            rx="1"
            fill={canStop ? "#dc2626" : "#666"}
          />
        </svg>
        <span>Stop</span>
      </button>

      <button
        type="button"
        className="idm-tool-btn"
        disabled={!canStopAll}
        onClick={onStopAll}
      >
        <svg width="36" height="34" viewBox="0 0 60 44" aria-hidden="true">
          <circle
            cx="30"
            cy="22"
            r="14"
            fill="none"
            stroke={canStopAll ? "#ea580c" : "#888"}
            strokeWidth="1.8"
          />
          <path
            d="M22 18 Q30 10 38 18 L36 28 Q30 34 24 28 Z"
            fill="none"
            stroke={canStopAll ? "#ea580c" : "#888"}
            strokeWidth="1.8"
          />
        </svg>
        <span>Stop All</span>
      </button>

      <button
        type="button"
        className="idm-tool-btn"
        disabled={!canDelete}
        onClick={onDelete}
      >
        <svg width="36" height="34" viewBox="0 0 60 44" aria-hidden="true">
          <path
            d="M22 16 h16 l-1.5 20 h-13 Z"
            fill="none"
            stroke="#c44"
            strokeWidth="1.8"
          />
          <line x1="20" y1="16" x2="40" y2="16" stroke="#c44" strokeWidth="1.8" />
          <rect
            x="26"
            y="12"
            width="8"
            height="4"
            fill="none"
            stroke="#c44"
            strokeWidth="1.4"
          />
        </svg>
        <span>Delete</span>
      </button>

      <button
        type="button"
        className="idm-tool-btn idm-tool-btn--multiline"
        disabled={!canDeleteCompleted}
        onClick={onDeleteCompleted}
      >
        <svg width="36" height="30" viewBox="0 0 60 42" aria-hidden="true">
          <path
            d="M22 14 h16 l-1.5 20 h-13 Z"
            fill="none"
            stroke="#e070a0"
            strokeWidth="1.8"
          />
          <line x1="20" y1="14" x2="40" y2="14" stroke="#e070a0" strokeWidth="1.8" />
          <path
            d="M25 22 L29 26 L36 18"
            fill="none"
            stroke="#e070a0"
            strokeWidth="2.2"
          />
        </svg>
        <span>
          Delete
          <br />
          Completed
        </span>
      </button>
    </div>
  );
}
