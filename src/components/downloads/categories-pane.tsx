import type { CategoryFilter } from "../../types/download";

interface CategoriesPaneProps {
  activeFilter: CategoryFilter;
  onSelectFilter: (filter: CategoryFilter) => void;
  onClosePane?: () => void;
}

export function CategoriesPane({
  activeFilter,
  onSelectFilter,
  onClosePane,
}: CategoriesPaneProps) {
  return (
    <aside className="idm-categories-pane" aria-label="Categories">
      <div className="idm-pane-header">
        <span>Categories</span>
        {onClosePane && (
          <button
            type="button"
            className="idm-pane-close"
            onClick={onClosePane}
            aria-label="Hide categories"
          >
            <svg width="10" height="10" viewBox="0 0 10 10">
              <line x1="1" y1="1" x2="9" y2="9" stroke="#666" strokeWidth="1.1" />
              <line x1="9" y1="1" x2="1" y2="9" stroke="#666" strokeWidth="1.1" />
            </svg>
          </button>
        )}
      </div>

      <div className="idm-categories-tree">
        <button
          type="button"
          className={`idm-cat-row ${activeFilter === "all" ? "idm-cat-row--active" : ""}`}
          onClick={() => onSelectFilter("all")}
        >
          <svg width="20" height="16" viewBox="0 0 26 16" aria-hidden="true">
            <path d="M1 3 h10 l2 2 v9 h-12 Z" fill="#f5d76e" stroke="#c9a227" strokeWidth="0.9" />
            <path d="M1 3 h6 v2 h-6 Z" fill="#e8c547" />
          </svg>
          <span>All Downloads</span>
        </button>

        <div className="idm-cat-children">
          <button
            type="button"
            className={`idm-cat-row idm-cat-row--child ${activeFilter === "compressed" ? "idm-cat-row--active" : ""}`}
            onClick={() => onSelectFilter("compressed")}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
              <rect x="1" y="2" width="12" height="10" rx="1" fill="none" stroke="#888" strokeWidth="1" />
              <path d="M3 5 h8 M3 8 h6" stroke="#888" strokeWidth="0.9" />
            </svg>
            <span>Compressed</span>
          </button>

          <button
            type="button"
            className={`idm-cat-row idm-cat-row--child ${activeFilter === "documents" ? "idm-cat-row--active" : ""}`}
            onClick={() => onSelectFilter("documents")}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
              <rect x="2" y="1" width="10" height="12" fill="#fff" stroke="#4a90d9" strokeWidth="1" />
              <line x1="4" y1="5" x2="10" y2="5" stroke="#4a90d9" strokeWidth="0.9" />
              <line x1="4" y1="8" x2="9" y2="8" stroke="#4a90d9" strokeWidth="0.9" />
            </svg>
            <span>Documents</span>
          </button>

          <button
            type="button"
            className={`idm-cat-row idm-cat-row--child ${activeFilter === "music" ? "idm-cat-row--active" : ""}`}
            onClick={() => onSelectFilter("music")}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
              <circle cx="7" cy="7" r="5" fill="none" stroke="#7c3aed" strokeWidth="1.2" />
              <path d="M6 5 L6 10 L10 7.5 Z" fill="#7c3aed" />
            </svg>
            <span>Music</span>
          </button>

          <button
            type="button"
            className={`idm-cat-row idm-cat-row--child ${activeFilter === "programs" ? "idm-cat-row--active" : ""}`}
            onClick={() => onSelectFilter("programs")}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
              <rect x="1" y="2" width="12" height="10" rx="1" fill="none" stroke="#2563eb" strokeWidth="1" />
              <rect x="3" y="4" width="8" height="5" fill="#dbeafe" />
            </svg>
            <span>Programs</span>
          </button>

          <button
            type="button"
            className={`idm-cat-row idm-cat-row--child ${activeFilter === "video" ? "idm-cat-row--active" : ""}`}
            onClick={() => onSelectFilter("video")}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
              <rect x="1" y="2" width="12" height="10" fill="none" stroke="#dc2626" strokeWidth="1" />
              <path d="M3 4 h8 M3 7 h8 M3 10 h8" stroke="#dc2626" strokeWidth="0.8" />
            </svg>
            <span>Video</span>
          </button>
        </div>

        <button
          type="button"
          className={`idm-cat-row ${activeFilter === "unfinished" ? "idm-cat-row--active" : ""}`}
          onClick={() => onSelectFilter("unfinished")}
        >
          <svg width="20" height="16" viewBox="0 0 20 16" aria-hidden="true">
            <path d="M0 2 h10 l2 2 v10 h-12 Z" fill="#f5d76e" stroke="#c9a227" strokeWidth="0.9" />
            <circle cx="14" cy="11" r="4" fill="#fff" stroke="#f59e0b" strokeWidth="1.1" />
          </svg>
          <span>Unfinished</span>
        </button>

        <button
          type="button"
          className={`idm-cat-row ${activeFilter === "finished" ? "idm-cat-row--active" : ""}`}
          onClick={() => onSelectFilter("finished")}
        >
          <svg width="20" height="16" viewBox="0 0 20 16" aria-hidden="true">
            <path d="M0 2 h10 l2 2 v10 h-12 Z" fill="#f5d76e" stroke="#c9a227" strokeWidth="0.9" />
            <path d="M10 9 L13 12 L18 6" fill="none" stroke="#22c55e" strokeWidth="1.8" />
          </svg>
          <span>Finished</span>
        </button>
      </div>
    </aside>
  );
}
