interface ProgressBarProps {
  percent: number;
  label?: string;
}

export function ProgressBar({ percent, label }: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, percent));

  return (
    <div className="idm-progress-track">
      <div className="idm-progress-fill" style={{ width: `${clamped}%` }} />
      {label !== undefined && (
        <span
          className={`idm-progress-text ${clamped >= 48 ? "idm-progress-text--light" : ""}`.trim()}
        >
          {label}
        </span>
      )}
    </div>
  );
}
