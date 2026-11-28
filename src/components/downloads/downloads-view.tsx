import { useEffect, useState, type MouseEvent } from "react";
import { useDownloads } from "../../hooks/use-downloads";
import { openFile, openFolder } from "../../lib/tauri";
import type { DownloadItem } from "../../types/download";
import { AddUrlDialog } from "../dialogs/add-url-dialog";
import { CompleteDialog } from "../dialogs/complete-dialog";
import { FileInfoDialog } from "../dialogs/file-info-dialog";
import { ProgressDialog } from "../dialogs/progress-dialog";
import { Button } from "../ui/button";
import { Checkbox } from "../ui/checkbox";
import { Dialog } from "../ui/dialog";
import { CategoriesPane } from "./categories-pane";
import { DownloadList } from "./download-list";
import { StatusBar } from "./status-bar";
import { Toolbar } from "./toolbar";

type MenuName = "tasks" | "file" | "downloads" | "view" | "help" | null;

interface ContextMenuState {
  x: number;
  y: number;
  item: DownloadItem;
}

export function DownloadsView() {
  const {
    downloads,
    categoryPaths,
    categoryFilter,
    setCategoryFilter,
    selectedId,
    setSelectedId,
    selectedDownload,
    sortColumn,
    sortDirection,
    toggleSort,
    anyActive,
    anyCompleted,
    totalBytesSum,
    totalSpeedBps,
    isAddUrlOpen,
    setIsAddUrlOpen,
    pendingProbe,
    setPendingProbe,
    progressDownload,
    setProgressDialogId,
    completeDialogEvent,
    setCompleteDialogEvent,
    deleteTargetId,
    setDeleteTargetId,
    bannerError,
    setBannerError,
    handleProbed,
    handleCreated,
    handleResumeSelected,
    handlePauseSelected,
    handleStopSelected,
    handleStopAll,
    handleConfirmDelete,
    handleDeleteCompleted,
    handleDoubleClickRow,
  } = useDownloads();

  const [showCategories, setShowCategories] = useState(true);
  const [openMenu, setOpenMenu] = useState<MenuName>(null);
  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null);
  const [deleteFileFromDisk, setDeleteFileFromDisk] = useState(false);

  useEffect(() => {
    function dismissMenus() {
      setOpenMenu(null);
      setContextMenu(null);
    }
    window.addEventListener("click", dismissMenus);
    return () => window.removeEventListener("click", dismissMenus);
  }, []);

  const selectedIsActive =
    selectedDownload !== null &&
    (selectedDownload.status === "probing" ||
      selectedDownload.status === "downloading" ||
      selectedDownload.status === "assembling");

  const canResume =
    selectedDownload !== null &&
    selectedDownload.status !== "completed" &&
    !selectedIsActive;

  function handleRowContextMenu(
    e: MouseEvent<HTMLTableRowElement>,
    item: DownloadItem,
  ) {
    e.preventDefault();
    e.stopPropagation();
    setSelectedId(item.id);
    setOpenMenu(null);
    setContextMenu({ x: e.clientX, y: e.clientY, item });
  }

  function openDeletePrompt(id: string) {
    setDeleteFileFromDisk(false);
    setDeleteTargetId(id);
  }

  return (
    <div className="idm-window">
      <nav
        className="idm-menubar"
        aria-label="Main menu"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="idm-menu-wrap">
          <button
            type="button"
            className={`idm-menu-trigger ${openMenu === "tasks" ? "idm-menu-trigger--open" : ""}`}
            onClick={() => setOpenMenu((m) => (m === "tasks" ? null : "tasks"))}
          >
            Tasks
          </button>
          {openMenu === "tasks" && (
            <div className="idm-menu-dropdown">
              <button
                type="button"
                onClick={() => {
                  setOpenMenu(null);
                  setIsAddUrlOpen(true);
                }}
              >
                Add new download...
              </button>
            </div>
          )}
        </div>

        <div className="idm-menu-wrap">
          <button
            type="button"
            className={`idm-menu-trigger ${openMenu === "file" ? "idm-menu-trigger--open" : ""}`}
            onClick={() => setOpenMenu((m) => (m === "file" ? null : "file"))}
          >
            File
          </button>
          {openMenu === "file" && (
            <div className="idm-menu-dropdown">
              <button
                type="button"
                disabled={selectedDownload?.status !== "completed"}
                onClick={() => {
                  setOpenMenu(null);
                  if (selectedDownload) {
                    void openFile(selectedDownload.savePath).catch((err) =>
                      setBannerError(String(err)),
                    );
                  }
                }}
              >
                Open
              </button>
              <button
                type="button"
                disabled={!selectedDownload}
                onClick={() => {
                  setOpenMenu(null);
                  if (selectedDownload) {
                    void openFolder(selectedDownload.savePath).catch((err) =>
                      setBannerError(String(err)),
                    );
                  }
                }}
              >
                Open folder
              </button>
              <div className="idm-menu-divider" />
              <button
                type="button"
                disabled={!selectedDownload}
                onClick={() => {
                  setOpenMenu(null);
                  if (selectedDownload) openDeletePrompt(selectedDownload.id);
                }}
              >
                Delete
              </button>
            </div>
          )}
        </div>

        <div className="idm-menu-wrap">
          <button
            type="button"
            className={`idm-menu-trigger ${openMenu === "downloads" ? "idm-menu-trigger--open" : ""}`}
            onClick={() => setOpenMenu((m) => (m === "downloads" ? null : "downloads"))}
          >
            Downloads
          </button>
          {openMenu === "downloads" && (
            <div className="idm-menu-dropdown">
              <button
                type="button"
                disabled={!canResume}
                onClick={() => {
                  setOpenMenu(null);
                  void handleResumeSelected();
                }}
              >
                Resume
              </button>
              <button
                type="button"
                disabled={!selectedIsActive}
                onClick={() => {
                  setOpenMenu(null);
                  void handlePauseSelected();
                }}
              >
                Pause
              </button>
              <button
                type="button"
                disabled={!selectedIsActive}
                onClick={() => {
                  setOpenMenu(null);
                  void handleStopSelected();
                }}
              >
                Stop
              </button>
              <button
                type="button"
                disabled={!anyActive}
                onClick={() => {
                  setOpenMenu(null);
                  void handleStopAll();
                }}
              >
                Stop All
              </button>
              <div className="idm-menu-divider" />
              <button
                type="button"
                disabled={!anyCompleted}
                onClick={() => {
                  setOpenMenu(null);
                  void handleDeleteCompleted();
                }}
              >
                Delete Completed
              </button>
            </div>
          )}
        </div>

        <div className="idm-menu-wrap">
          <button
            type="button"
            className={`idm-menu-trigger ${openMenu === "view" ? "idm-menu-trigger--open" : ""}`}
            onClick={() => setOpenMenu((m) => (m === "view" ? null : "view"))}
          >
            View
          </button>
          {openMenu === "view" && (
            <div className="idm-menu-dropdown">
              <button
                type="button"
                onClick={() => {
                  setOpenMenu(null);
                  setShowCategories((v) => !v);
                }}
              >
                {showCategories ? "✓ Show Categories" : "Show Categories"}
              </button>
            </div>
          )}
        </div>
      </nav>

      <Toolbar
        canResume={canResume}
        canStop={selectedIsActive}
        canStopAll={anyActive}
        canDelete={selectedDownload !== null}
        canDeleteCompleted={anyCompleted}
        onAddUrl={() => setIsAddUrlOpen(true)}
        onResume={() => {
          void handleResumeSelected();
        }}
        onStop={() => {
          void handleStopSelected();
        }}
        onStopAll={() => {
          void handleStopAll();
        }}
        onDelete={() => {
          if (selectedDownload) openDeletePrompt(selectedDownload.id);
        }}
        onDeleteCompleted={() => {
          void handleDeleteCompleted();
        }}
      />

      {bannerError && (
        <div className="idm-banner-error">
          <span>{bannerError}</span>
          <button type="button" onClick={() => setBannerError(null)}>
            Dismiss
          </button>
        </div>
      )}

      <main className="idm-workspace">
        {showCategories && (
          <CategoriesPane
            activeFilter={categoryFilter}
            onSelectFilter={setCategoryFilter}
            onClosePane={() => setShowCategories(false)}
          />
        )}
        <DownloadList
          downloads={downloads}
          selectedId={selectedId}
          sortColumn={sortColumn}
          sortDirection={sortDirection}
          onSort={toggleSort}
          onSelect={setSelectedId}
          onDoubleClick={handleDoubleClickRow}
          onContextMenu={handleRowContextMenu}
        />
      </main>

      <StatusBar
        visibleCount={downloads.length}
        selectedCount={selectedDownload ? 1 : 0}
        totalBytes={totalBytesSum}
        speedBps={totalSpeedBps}
      />

      {contextMenu && (
        <div
          className="idm-context-menu"
          style={{ left: contextMenu.x, top: contextMenu.y }}
          onClick={(e) => e.stopPropagation()}
        >
          {contextMenu.item.status === "completed" ? (
            <>
              <button
                type="button"
                onClick={() => {
                  const target = contextMenu.item;
                  setContextMenu(null);
                  void openFile(target.savePath).catch((err) =>
                    setBannerError(String(err)),
                  );
                }}
              >
                Open
              </button>
              <button
                type="button"
                onClick={() => {
                  const target = contextMenu.item;
                  setContextMenu(null);
                  void openFolder(target.savePath).catch((err) =>
                    setBannerError(String(err)),
                  );
                }}
              >
                Open folder
              </button>
            </>
          ) : (
            <>
              <button
                type="button"
                onClick={() => {
                  const target = contextMenu.item;
                  setContextMenu(null);
                  setProgressDialogId(target.id);
                }}
              >
                Show progress
              </button>
              {contextMenu.item.status === "downloading" ||
              contextMenu.item.status === "probing" ? (
                <>
                  <button
                    type="button"
                    onClick={() => {
                      setContextMenu(null);
                      void handlePauseSelected();
                    }}
                  >
                    Pause
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setContextMenu(null);
                      void handleStopSelected();
                    }}
                  >
                    Stop
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  onClick={() => {
                    setContextMenu(null);
                    void handleResumeSelected();
                  }}
                >
                  Resume
                </button>
              )}
            </>
          )}
          <div className="idm-menu-divider" />
          <button
            type="button"
            onClick={() => {
              const target = contextMenu.item;
              setContextMenu(null);
              openDeletePrompt(target.id);
            }}
          >
            Delete
          </button>
        </div>
      )}

      {isAddUrlOpen && (
        <AddUrlDialog
          onClose={() => setIsAddUrlOpen(false)}
          onProbed={handleProbed}
        />
      )}

      {pendingProbe && (
        <FileInfoDialog
          probe={pendingProbe.probe}
          auth={pendingProbe.auth}
          categoryPaths={categoryPaths}
          onClose={() => setPendingProbe(null)}
          onCreated={(item, started) => {
            void handleCreated(item, started);
          }}
        />
      )}

      {progressDownload && (
        <ProgressDialog
          download={progressDownload}
          onClose={() => setProgressDialogId(null)}
        />
      )}

      {completeDialogEvent && (
        <CompleteDialog
          finished={completeDialogEvent}
          onClose={() => setCompleteDialogEvent(null)}
        />
      )}

      {deleteTargetId && (
        <Dialog
          title="Delete Download"
          width={360}
          onClose={() => setDeleteTargetId(null)}
        >
          <div className="delete-confirm-body">
            <p>Remove the selected download from the list?</p>
            <Checkbox
              label="Also delete downloaded file from disk"
              checked={deleteFileFromDisk}
              onChange={(e) => setDeleteFileFromDisk(e.target.checked)}
            />
            <div className="delete-confirm-actions">
              <Button
                variant="primary"
                onClick={() => {
                  void handleConfirmDelete(deleteFileFromDisk);
                }}
              >
                OK
              </Button>
              <Button onClick={() => setDeleteTargetId(null)}>Cancel</Button>
            </div>
          </div>
        </Dialog>
      )}
    </div>
  );
}
