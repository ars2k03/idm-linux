import type { MouseEvent } from "react";
import type { SortColumn, SortDirection } from "../../hooks/use-downloads";
import type { DownloadItem } from "../../types/download";
import { DownloadRow } from "./download-row";

interface DownloadListProps {
  downloads: DownloadItem[];
  selectedId: string | null;
  sortColumn: SortColumn;
  sortDirection: SortDirection;
  onSort: (column: SortColumn) => void;
  onSelect: (id: string) => void;
  onDoubleClick: (item: DownloadItem) => void;
  onContextMenu: (e: MouseEvent<HTMLTableRowElement>, item: DownloadItem) => void;
}

const COLUMNS: { key: SortColumn; label: string; width: string }[] = [
  { key: "fileName", label: "File Name", width: "26%" },
  { key: "size", label: "Size", width: "10%" },
  { key: "status", label: "Status", width: "14%" },
  { key: "timeLeft", label: "Time left", width: "11%" },
  { key: "transferRate", label: "Transfer rate", width: "13%" },
  { key: "lastTryDate", label: "Last Try Date", width: "14%" },
  { key: "description", label: "Description", width: "12%" },
];

const MIN_GRID_ROWS = 18;

export function DownloadList({
  downloads,
  selectedId,
  sortColumn,
  sortDirection,
  onSort,
  onSelect,
  onDoubleClick,
  onContextMenu,
}: DownloadListProps) {
  const fillerCount = Math.max(0, MIN_GRID_ROWS - downloads.length);

  return (
    <div className="idm-list-pane">
      <table className="idm-list-table">
        <thead>
          <tr>
            {COLUMNS.map((col) => {
              const active = sortColumn === col.key;
              const indicator = active ? (sortDirection === "asc" ? "▲ " : "▼ ") : "";
              return (
                <th
                  key={col.key}
                  style={{ width: col.width }}
                  onClick={() => onSort(col.key)}
                >
                  {indicator}
                  {col.label}
                </th>
              );
            })}
          </tr>
        </thead>
        <tbody>
          {downloads.map((item) => (
            <DownloadRow
              key={item.id}
              item={item}
              selected={item.id === selectedId}
              onSelect={() => onSelect(item.id)}
              onDoubleClick={() => onDoubleClick(item)}
              onContextMenu={(e) => onContextMenu(e, item)}
            />
          ))}
          {Array.from({ length: fillerCount }, (_, idx) => (
            <tr key={`empty-${idx}`} className="idm-list-row idm-list-row--empty">
              <td />
              <td />
              <td />
              <td />
              <td />
              <td />
              <td />
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
