# Rustyroll `PlayerBackend` & CEF Helper IPC Contract

Rustyroll isolates login and video playback behind `rustyroll_core::player::PlayerBackend` so the shared Rust core and UI work across macOS, Windows, and Linux.

## Backends

| Platform | Primary Backend | Fallback Backend | Idle Memory |
| --- | --- | --- | --- |
| macOS | Lazy `WKWebView` (same-window child) | Out-of-process `rustyroll-cef-helper` | 0 MB player overhead |
| Windows | Lazy `WebView2` (planned) | Out-of-process `rustyroll-cef-helper` | 0 MB player overhead |
| Linux | Out-of-process `rustyroll-cef-helper` | — | 0 MB when closed |

## Out-of-Process CEF Helper Protocol (JSON lines over stdio / local socket)

Types are defined in `crates/rustyroll-core/src/player/cef_helper.rs`.

### Main App → Helper (`CefHelperCommand`)

```json
{ "cmd": "open", "url": "https://www.crunchyroll.com/watch/...", "title": "Episode 1" }
{ "cmd": "pause" }
{ "cmd": "resume" }
{ "cmd": "seek", "position_seconds": 120.5 }
{ "cmd": "close" }
```

### Helper → Main App (`CefHelperEvent`)

```json
{ "event": "ready" }
{ "event": "progress", "position_seconds": 120.5, "duration_seconds": 1440.0 }
{ "event": "closed" }
{ "event": "error", "message": "Playback failed" }
```

## Lifecycle Rule

On macOS and Windows, the helper binary is **never started** unless the user selects the fallback backend or the primary engine fails. Closing playback terminates the helper process immediately.
