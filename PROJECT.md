# PROJECT.md — idm-linux

## Main idea

A desktop download manager for Linux that works like **Internet Download Manager (IDM)** — same look, same basic feel — but starts with only what a normal user needs every day.

The core job is one thing: **given a link, download the file as fast as practical and save it.**

## What it is

- IDM-style UI (reference: `public/idm-*.svg`)
- Paste / add URL → choose save path → start download
- Multi-connection download (when the server supports `Range`) for highest practical speed
- YouTube video URL support (`yt-dlp` + `ffmpeg` merge)
- Pause / resume / stop / delete
- Progress, speed, and time left
- Open file / Open folder when finished

## What it is not (for now)

No scheduler, site grabber, complex queues, deep proxy/options UI, Tell a Friend, or other advanced IDM extras. Those come later only if needed.

## How it’s built

| Part | Role |
|---|---|
| **React + Vite** | UI (IDM-like screens) |
| **Rust (Tauri 2 core)** | Real download engine, file I/O, state |
| **Tauri IPC** | Bridge between UI and engine |

The UI only renders and sends commands. Real downloading, resume, and segmentation live in Rust.

## Success looks like

A user copies a link, pastes it into the app, picks where to save, hits Download — the file arrives quickly, progress is clear, and they can open it when done. No dummy or fake progress; a production-ready core.
