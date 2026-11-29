# STRUCTURE.md — idm-linux

```
idm-linux/
├── AGENTS.md
├── PROJECT.md
├── STRUCTURE.md
├── README.md
├── package.json
├── package-lock.json
├── tsconfig.json
├── tsconfig.node.json
├── vite.config.ts
├── index.html
├── public/
│   ├── idm-icon.svg
│   ├── idm-main-window.svg
│   ├── idm-add-url.svg
│   ├── idm-download-file-info.svg
│   ├── idm-download-progress.svg
│   └── idm-download-complete.svg
├── src/
│   ├── main.tsx
│   ├── vite-env.d.ts
│   ├── app/
│   │   ├── app.tsx
│   │   ├── app.css
│   │   └── providers.tsx
│   ├── components/
│   │   ├── ui/
│   │   │   ├── button.tsx
│   │   │   ├── dialog.tsx
│   │   │   ├── text-field.tsx
│   │   │   ├── checkbox.tsx
│   │   │   └── progress-bar.tsx
│   │   ├── downloads/
│   │   │   ├── downloads-view.tsx
│   │   │   ├── toolbar.tsx
│   │   │   ├── categories-pane.tsx
│   │   │   ├── download-list.tsx
│   │   │   ├── download-row.tsx
│   │   │   └── status-bar.tsx
│   │   └── dialogs/
│   │       ├── add-url-dialog.tsx
│   │       ├── file-info-dialog.tsx
│   │       ├── progress-dialog.tsx
│   │       ├── segment-chart.tsx
│   │       └── complete-dialog.tsx
│   ├── hooks/
│   │   ├── use-downloads.ts
│   │   ├── use-add-url.ts
│   │   ├── use-file-info.ts
│   │   ├── use-progress.ts
│   │   └── use-complete.ts
│   ├── lib/
│   │   └── tauri/
│   │       ├── commands.ts
│   │       ├── events.ts
│   │       └── index.ts
│   ├── types/
│   │   ├── download.ts
│   │   └── events.ts
│   └── utils/
│       ├── format-bytes.ts
│       ├── format-speed.ts
│       └── format-eta.ts
└── src-tauri/
    ├── Cargo.toml
    ├── Cargo.lock
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities/
    │   └── default.json
    ├── icons/
    └── src/
        ├── main.rs
        ├── lib.rs
        ├── error.rs
        ├── commands.rs
        ├── commands/
        │   ├── downloads.rs
        │   └── shell.rs
        ├── engine.rs
        ├── engine/
        │   ├── task.rs
        │   ├── runner.rs
        │   ├── probe.rs
        │   ├── headers.rs
        │   ├── validation.rs
        │   ├── segment.rs
        │   ├── worker.rs
        │   ├── writer.rs
        │   ├── resume.rs
        │   ├── assemble.rs
        │   └── ytdlp.rs
        ├── state.rs
        ├── state/
        │   ├── app_state.rs
        │   ├── registry.rs
        │   └── persist.rs
        ├── model.rs
        └── model/
            ├── download.rs
            ├── status.rs
            └── progress.rs
```
