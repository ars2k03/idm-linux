import type { SegmentState } from "../../types/download";

interface SegmentChartProps {
  segments: SegmentState[];
  totalBytes: number | null;
  downloadedBytes: number;
}

export function SegmentChart({
  segments,
  totalBytes,
  downloadedBytes,
}: SegmentChartProps) {
  if (segments.length === 0) {
    return (
      <div className="segment-chart">
        <div className="segment-cell" style={{ width: "100%" }}>
          <div className="segment-start-line" />
        </div>
      </div>
    );
  }

  if (totalBytes === null || totalBytes === 0) {
    const filled = totalBytes === 0 || downloadedBytes > 0 ? "100%" : "0%";
    return (
      <div className="segment-chart">
        <div className="segment-cell" style={{ width: "100%" }}>
          <div className="segment-start-line" />
          <div className="segment-fill" style={{ width: filled }} />
        </div>
      </div>
    );
  }

  return (
    <div className="segment-chart">
      {segments.map((seg) => {
        const span = Math.max(1, seg.end - seg.start + 1);
        const widthPct = (span / totalBytes) * 100;
        const fillPct = Math.min(100, Math.max(0, (seg.downloaded / span) * 100));
        return (
          <div
            key={seg.index}
            className="segment-cell"
            style={{ width: `${widthPct}%` }}
            title={`Connection ${seg.index}: ${Math.round(fillPct)}%`}
          >
            <div className="segment-fill" style={{ width: `${fillPct}%` }} />
            <div className="segment-start-line" />
          </div>
        );
      })}
    </div>
  );
}
