# AGENTS.md — idm-linux

## Canonical docs (strict)

Agents **must** read and **strictly follow**:

1. [`PROJECT.md`](./PROJECT.md) — product idea, scope, success criteria  
2. [`STRUCTURE.md`](./STRUCTURE.md) — final folder/file layout  

Do not invent a different architecture, feature set, or directory tree. If code and `STRUCTURE.md` disagree, change the code to match `STRUCTURE.md` (or update `STRUCTURE.md` only when the user explicitly asks). If behavior and `PROJECT.md` disagree, change the code to match `PROJECT.md`.

Internet Download Manager–class desktop download manager for Linux. UI and behavior match real IDM for the basic user path. No redesign. No toy/demo code.

## Product scope (MVP only)

Build only what a normal user needs every day (see `PROJECT.md`):

1. Paste / enter a URL
2. Choose save path
3. Start download at highest practical speed (multi-connection when the server allows `Range`)
4. Pause / resume / stop / delete
5. See progress, speed, time left, status
6. Open file / open folder when done

Do **not** add scheduler, site grabber, queues UI, proxy tabs, dial-up, sounds, Tell a Friend, Registration, or other IDM extras unless the user explicitly asks.

UI reference SVGs in `public/` (match these, do not invent a different layout):

- `idm-main-window.svg`
- `idm-add-url.svg`
- `idm-download-file-info.svg`
- `idm-download-progress.svg`
- `idm-download-complete.svg`

## Stack (use current docs, not memory)

| Layer | Tech |
|---|---|
| Shell | Tauri **2** (`@tauri-apps/api` v2, `@tauri-apps/cli` v2) |
| UI | React **19**, TypeScript, Vite **8** |
| Core | Rust (edition from `src-tauri/Cargo.toml`), Tokio |
| HTTP | `reqwest` (rustls), streaming bodies, `Range` / `Content-Range` |
| IPC | Tauri commands + events |

Before writing non-trivial code, check latest official docs (web search or fetch):

- https://v2.tauri.app/
- https://v2.tauri.app/develop/calling-rust/
- https://v2.tauri.app/develop/state-management/
- https://v2.tauri.app/concept/process-model/
- https://react.dev/
- https://vite.dev/
- https://doc.rust-lang.org/book/ / https://docs.rs/ for crates you add

Prefer current crate APIs from docs.rs over outdated blog snippets.

## Structure

Follow [`STRUCTURE.md`](./STRUCTURE.md) exactly. Place new files only where that tree defines them. Do not add extra parallel folders at `src/` root or extra engine crates unless the user updates `STRUCTURE.md`.

## Architecture rules

- **Business logic and network I/O live in Rust.** The webview never holds secrets and never implements the download protocol.
- Commands are thin (`commands/`). Heavy work is `async` on Tokio inside `engine/`.
- Push progress to the UI with Tauri **events** (not polling loops from the frontend).
- Shared mutable state uses Tauri `State` + async-safe interior mutability. No data races.
- Frontend is organized by layer (`app/`, `components/`, `hooks/`, `lib/`, `types/`, `utils/`).
- One dependency direction: `app` → `components` → `hooks` → `lib` / `utils` / `types` (`utils` and `types` never import `components`, `hooks`, or `app`).

## Download engine (must be real, not fake)

- Probe with ranged GET (`Range: bytes=0-0`); treat `206` + `Content-Range` as resumable/parallel; fall back to single-stream on `200`.
- When ranges work: split into segments, fetch with bounded concurrency, write at fixed file offsets (stream to disk — do not buffer whole files in RAM).
- Persist resume metadata (sidecar or journal) so pause/crash can continue without restarting from byte 0.
- Honour `If-Range` / validators when resuming so a changed remote file does not corrupt the partial.
- On finish: verify size, atomic rename from temp/partial to final path.
- Report: bytes done, total, speed, ETA, status, per-connection progress when segmented.
- Retries are per-segment with backoff; one failed segment must not wipe completed segments.

## Code quality (non-negotiable)

- **No comments in source code** (Rust, TS, TSX, CSS). Names and structure carry meaning. Docs belong in `AGENTS.md` / `PROJECT.md` / `STRUCTURE.md` / README only.
- **No dummy / scaffold / leftover template code.** Delete Tauri greet demo, logo rows, unused assets, dead deps as soon as real UI lands.
- **No placeholder implementations** that pretend to download. Ship working paths or leave the feature unexposed.
- Clean, neat, consistent naming. Prefer clarity over cleverness.
- Strict TypeScript. No `any`. Shared DTOs match Rust serde shapes.
- Rust: idiomatic errors (`thiserror` / `anyhow` at boundaries), no `unwrap` in production paths.
- Keep diffs focused. Do not drive-by refactor unrelated files.
- Match IDM visuals from the SVG references: layout, labels, toolbar actions for the MVP surface only (disable/hide non-MVP chrome rather than inventing new UI).

## IPC surface (MVP target)

Commands (names may vary; keep them typed and stable):

- `add_download` / `start_download` / `pause_download` / `resume_download` / `stop_download` / `remove_download`
- `list_downloads` / `get_download`
- `open_file` / `open_folder`
- `pick_save_path` (dialog)

Events:

- `download://progress`
- `download://status`
- `download://finished`
- `download://error`

## Security & permissions

- Least privilege: only the Tauri capabilities the app needs (fs scope limited to user-chosen paths / download dir, http as required).
- Validate every command argument on the Rust side.
- Never trust the frontend for path escape or URL scheme abuse (allow `http`/`https` only unless explicitly extended).

## Workflow for agents

1. Read `PROJECT.md` and `STRUCTURE.md` first; then this file and the SVG references.
2. Confirm latest Tauri / crate / React APIs with current docs when unsure.
3. Prefer small vertical slices: one working flow (paste → save → download → complete) before polishing extras.
4. Remove template/demo code when replacing it; do not leave both.
5. Do not expand product scope past MVP unless the user asks.
6. Never diverge from `PROJECT.md` scope or `STRUCTURE.md` layout without an explicit user request to change those docs.
