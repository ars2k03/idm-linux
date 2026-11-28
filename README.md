<div align="center">
  <img src="public/idm-icon.svg" alt="idm-linux logo" width="112" height="112" />
  <h1>idm-linux</h1>
  <p>
    <strong>Internet Download Manager–class desktop download manager for Linux</strong>
  </p>
  <p>
    Built with Rust, Tokio, Tauri 2, React 19, TypeScript, and Vite 8.
  </p>
  <p>
    <img src="https://img.shields.io/badge/Tauri-2.12-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/Rust-Edition%202024-000000?logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black" alt="React 19" />
    <img src="https://img.shields.io/badge/Platform-Linux-FCC624?logo=linux&logoColor=black" alt="Linux" />
    <a href="./LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-green.svg" alt="MIT License" />
    </a>
  </p>
</div>

---

## Overview

**idm-linux** brings the familiar look, responsiveness, and multi-connection download workflow of classic Internet Download Manager (IDM) to Linux desktops. All HTTP networking, byte-range segmentation, disk streaming, and resume metadata live in an asynchronous Rust/Tokio engine, while React renders the classic desktop interface over Tauri IPC.

## Features

- **Multi-Connection Accelerated Downloads** — Probes servers with `Range: bytes=0-0` (`206 Partial Content` + `Content-Range`), splits resumable files into up to 8 parallel byte-range segments, and falls back to single-stream `200 OK` when range requests are unsupported.
- **Direct Offset Disk Streaming** — Streams chunks directly to disk at fixed byte offsets (`.idm.part`) without buffering entire files in memory.
- **Persistent Pause & Resume** — Saves per-segment progress in `.idm.meta` sidecars and honors `ETag` / `Last-Modified` / `If-Range` validators so paused or interrupted downloads resume safely without corruption (and cleanly restart if the remote file changes).
- **Per-Segment Retry with Backoff** — Retries transient network, `408`, `429`, and `5xx` errors per segment with exponential backoff without wiping already-completed segments.
- **Atomic Finalization** — Syncs to disk, verifies final byte length, and atomically renames `.idm.part` to the destination path.
- **Classic IDM Desktop Experience**:
  - **Main Window** with Menu Bar, Toolbar (`Add URL`, `Resume`, `Stop`, `Stop All`, `Delete`, `Delete Completed`), Categories filter tree, sortable Download List, Context Menu, and Status Bar.
  - **Add URL Dialog** with optional HTTP Basic Authorization (`Use authorization`).
  - **Download File Info Dialog** showing probed host, latency, file size, resume capability, category selection, remembered category save paths, and native file picker (`...`).
  - **Download Progress Dialog** with live transfer rate, ETA, overall progress bar, per-connection segment chart, and collapsible connections table.
  - **Download Complete Dialog** with `Open`, `Open folder`, and `"Don't show this dialog again"` preference.

## Architecture

| Layer | Technology | Responsibility |
|---|---|---|
| **Desktop Shell & IPC** | Tauri 2 | Native window, file dialog, file/folder opener, event push |
| **Core Download Engine** | Rust + Tokio + `reqwest` (rustls) | Probing, 8-way range segmentation, offset I/O, retries, resume, atomic assembly |
| **State & Persistence** | `RwLock` + atomic JSON | Download registry and category path persistence |
| **User Interface** | React 19 + TypeScript + Vite 8 | Classic IDM window & dialogs driven by Tauri events |

```
app/ ──▶ components/ ──▶ hooks/ ──▶ lib/tauri/ (IPC) ──▶ src-tauri (Rust engine)
```

For detailed specifications, see [PROJECT.md](./PROJECT.md) and [STRUCTURE.md](./STRUCTURE.md).

## Prerequisites (Linux)

- **Rust** (stable toolchain via [rustup](https://rustup.rs/))
- **Node.js** (v20+ recommended) and **npm**
- **System dependencies** for Tauri 2 on Debian / Ubuntu / Kali:

```bash
sudo apt update
sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

## Getting Started

```bash
git clone https://github.com/ars2k03/idm-linux.git
cd idm-linux

npm install
npm run tauri dev
```

### Build & Test

```bash
# Type-check and build frontend bundle
npm run build

# Run Rust engine unit and integration tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build production desktop package (.deb / .rpm / AppImage)
npm run tauri build
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) before opening a pull request or merge request.

## License

This project is licensed under the **MIT License** — see the [LICENSE](./LICENSE) file for details.
