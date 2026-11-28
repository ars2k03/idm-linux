# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-11-28

### Added
- Multi-connection HTTP/HTTPS download engine in Rust (`Range: bytes=0-0` probing, up to 8 parallel segments, `200 OK` fallback).
- Direct offset disk streaming (`.idm.part`) with `.idm.meta` resume sidecars and `If-Range` / `ETag` / `Last-Modified` validation.
- Per-segment exponential backoff retries, size verification, and atomic final file rename.
- Classic IDM desktop interface in React 19 + Tauri 2 (Main window, Add URL, File Info, Progress with segment chart, Complete dialog).
- Native save dialog (`pick_save_path`) and system file/folder openers (`open_file`, `open_folder`).
