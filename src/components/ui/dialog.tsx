import type { ReactNode } from "react";

interface DialogProps {
  title: string;
  width: number;
  onClose: () => void;
  onMinimize?: () => void;
  children: ReactNode;
}

export function Dialog({
  title,
  width,
  onClose,
  onMinimize,
  children,
}: DialogProps) {
  return (
    <div className="idm-dialog-backdrop" role="dialog" aria-modal="true" aria-label={title}>
      <div className="idm-dialog" style={{ width }}>
        <div className="idm-dialog-titlebar">
          <div className="idm-dialog-title-left">
            <svg width="16" height="16" viewBox="0 0 18 18" aria-hidden="true">
              <circle cx="8" cy="9" r="7" fill="none" stroke="#2e8b57" strokeWidth="1.4" />
              <ellipse cx="8" cy="9" rx="3" ry="7" fill="none" stroke="#2e8b57" strokeWidth="0.9" />
              <line x1="1" y1="9" x2="15" y2="9" stroke="#2e8b57" strokeWidth="0.9" />
              <path d="M12 3 L16 9 L12 9 Z" fill="#1e90ff" />
            </svg>
            <span className="idm-dialog-title">{title}</span>
          </div>
          <div className="idm-dialog-captions">
            {onMinimize && (
              <button
                type="button"
                className="idm-caption-btn"
                onClick={onMinimize}
                aria-label="Hide dialog"
                title="Hide to main window"
              >
                <svg width="12" height="12" viewBox="0 0 12 12">
                  <line x1="2" y1="7" x2="10" y2="7" stroke="#555" strokeWidth="1.2" />
                </svg>
              </button>
            )}
            <button
              type="button"
              className="idm-caption-btn"
              onClick={onClose}
              aria-label="Close"
            >
              <svg width="12" height="12" viewBox="0 0 12 12">
                <line x1="2" y1="2" x2="10" y2="10" stroke="#555" strokeWidth="1.2" />
                <line x1="10" y1="2" x2="2" y2="10" stroke="#555" strokeWidth="1.2" />
              </svg>
            </button>
          </div>
        </div>
        <div className="idm-dialog-body">{children}</div>
      </div>
    </div>
  );
}
