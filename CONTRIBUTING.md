# Contributing to idm-linux

Thank you for your interest in contributing to **idm-linux**!

## Development Setup

1. Install the Linux system dependencies listed in [README.md](./README.md).
2. Install frontend dependencies:
   ```bash
   npm install
   ```
3. Start the app in development mode:
   ```bash
   npm run tauri dev
   ```

## Project Conventions

- Read [PROJECT.md](./PROJECT.md), [STRUCTURE.md](./STRUCTURE.md), and [AGENTS.md](./AGENTS.md) before making architectural changes.
- Keep all download protocol logic, disk I/O, and credentials inside `src-tauri/src/`.
- Keep the frontend strictly layered (`app/` -> `components/` -> `hooks/` -> `lib/`, `utils/`, `types/`).
- Avoid `any` in TypeScript and avoid `unwrap()` in Rust production paths.
- Keep source code clean and comment-free; place documentation in Markdown files.

## Verification Before Submitting

Run both checks locally and ensure they pass with zero errors:

```bash
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

## Submitting Changes

- Fork the repository and create a topic branch from `main`.
- Write clear, concise commit messages describing **why** the change was made.
- Open a Pull Request (GitHub) or Merge Request (GitLab) against `main`.
