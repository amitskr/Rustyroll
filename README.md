<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/icon-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="./assets/icon-light.png">
  <img alt="Rustyroll" src="./assets/icon-dark.png" width="128" height="128">
</picture>

# Rustyroll

A lightweight, Netflix-inspired Crunchyroll desktop client written in Rust.<br>
Low memory footprint, native OS WebView playback, no bundled Chromium overhead.

![platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20(planned)%20%7C%20Linux%20(planned)-2563EB)
![release](https://img.shields.io/github/v/release/amitskr/Rustyroll?label=release&color=0EA5E9)
![downloads](https://img.shields.io/github/downloads/amitskr/Rustyroll/total?label=downloads&color=E11D48)
![built with](https://img.shields.io/badge/built%20with-Rust-D97706)
![license](https://img.shields.io/badge/license-MIT-65A30D)

</div>

---

## Why Rustyroll?

Most desktop streaming wrappers bundle **Electron / Chromium**, adding **150–300+ MB** on disk and hundreds of megabytes of idle RAM before you even press play.

**Rustyroll** takes a different approach: keep the backend in **pure Rust**, reuse the operating system's built-in web/DRM engine whenever available, and only mount the video playback WebView **when you actually watch an episode**. When you close the player, that WebView is destroyed and its memory is freed immediately.

---

## Features

- **Netflix-inspired dark UI** — Deep `#141414` theme with floating overlay titlebar, full-bleed hero banner, horizontal carousels, and clean hover cards.
- **Same-window Lazy `WKWebView` playback (macOS)** — Clicking **Play** mounts the player directly inside the main window below the Rustyroll top bar. No pop-up player windows, and no wasted RAM while browsing.
- **Video-only focus mode** — Automatically skips series landing pages straight into the episode player and hides surrounding website headers, footers, comments, and cookie banners.
- **Continue Watching & full Watch History** — Fetches your recent watch history (including in-progress, finished, and newly started episodes) with progress bars and a dedicated **View History** grid view.
- **Multi-season episode picker** — Series with multiple seasons include a clean dropdown (`Season 1`, `Season 2`, …) with episode thumbnails, durations, and direct playback.
- **My List & live search** — Synced watchlist when signed in, plus instant debounced search across Crunchyroll.
- **Safe, password-free login** — Opens Crunchyroll's real sign-in page inside a temporary `WKWebView` (2FA and passkeys work natively), captures the session state, and closes/destroys the login window automatically.
- **Keyboard shortcuts** — Press `Esc` to close the series modal or immediately destroy the active playback WebView.
- **Custom display name** — Override the top-right account label directly from Settings.
- **Tiny bundle size** — ~19 MB release `.app` on macOS.

---

## How Login & Feed Sync Work

### 1. Login Flow (Lazy Login `WKWebView`)
Rustyroll never sees, handles, or stores your Crunchyroll password.

1. Clicking **Sign In** spawns a temporary `WKWebView` pointed at `https://www.crunchyroll.com/login` with a modern macOS Safari `User-Agent`.
2. You sign in directly on Crunchyroll's real login page — **2FA, passkeys, and profile selection** work natively.
3. Once signed in, Rustyroll detects the active session via the WebView cookie store (`etp_rt`) and/or DOM profile marker, records the session state locally (`~/Library/Application Support/Rustyroll/etp_rt.token` with `0600` permissions, cleared on Sign Out), and **closes the login `WKWebView` on the main thread**.

### 2. Fetching the Crunchyroll Feed
All catalog, search, watchlist, watch history, and episode logic lives inside the UI-agnostic **`rustyroll-core`** crate (`crates/rustyroll-core/src/crunchyroll_catalog.rs`), powered by `crunchyroll-rs`:
- **Trending / Newly Added / Latest Episodes** via Crunchyroll browse endpoints.
- **Search** with debounced live queries from the top bar.
- **Seasons & Episodes** fetched per series with thumbnails, episode numbers, and direct `/watch/...` URLs.
- **Continue Watching & Watchlist** unlocked automatically when an authenticated `etp_rt` session is available.

---

## Key Design Decisions

### Why Lazy `WKWebView` instead of `AVPlayer` on macOS?
Both `AVPlayer` and `WKWebView` use Apple's built-in frameworks (**0 MB** extra disk size) and rely on **Apple `AVFoundation` + FairPlay** under the hood for DRM video.

| Consideration | Direct `AVPlayer` | Lazy `WKWebView` (Chosen) |
| --- | --- | --- |
| Memory while idle | 0 MB | **0 MB** (destroyed on close) |
| Memory during playback | Lowest (~tens of MB) | Moderate (WebKit process, freed on close) |
| FairPlay DRM handshake | Custom SPC/CKC implementation required | **Handled automatically** by Crunchyroll's web player |
| Subtitles & audio tracks | Manual parsing & wiring | **Works out of the box** |
| Maintenance on site changes | High (breaks if handshake changes) | **Low** |

**Why we chose Lazy `WKWebView`:** It delivers reliable FairPlay DRM playback, subtitles, and audio switching in days with far less brittle maintenance — while our `PlayerBackend` trait keeps the door open for a direct `AVPlayer` backend later.

### Why NOT `libmpv`, Obscura, or Ladybird?
- **`libmpv`**: Great for local files and non-DRM streams, but has **no commercial DRM** (FairPlay/Widevine) support.
- **Obscura**: Headless Rust+V8 scraping engine — no GUI video compositor or DRM Content Decryption Module (CDM).
- **Ladybird**: Still experimental and does not ship commercial DRM support.
- **Modifying a browser to add DRM**: Widevine and FairPlay CDMs are closed-source, cryptographically signed binaries/hardware modules.

### Why Tauri v2 now + Pure Rust UI later?
- **Tauri v2 (current):** Reuses macOS's built-in `WKWebView`, giving us the sleek Netflix-inspired UI with almost zero disk bloat compared to Electron.
- **Pure Rust UI (planned):** Because `rustyroll-core` has **zero dependency on Tauri**, a second native UI crate (`iced` / `egui`) can plug straight into the same backend. Users will eventually be able to **choose their preferred UI mode** on first launch or in Settings — and when using the native UI, the web UI won't even initialize (**0 MB** webview RAM while browsing).

---

## Architecture

```text
rustyroll-app/
├── Cargo.toml                  # Cargo workspace root
├── crates/
│   └── rustyroll-core/         # Shared pure-Rust backend (UI-agnostic)
│       └── src/
│           ├── config.rs       # AppConfig (UiMode, PlayerBackendKind, Safari UA)
│           ├── auth.rs         # Session validation & metadata helpers
│           ├── store.rs        # Local JSON persistence (~/Library/Application Support/Rustyroll)
│           ├── api.rs          # Shared catalog/profile models
│           ├── crunchyroll_catalog.rs  # Crunchyroll feed, search, watchlist, history, episodes
│           └── player/
│               ├── mod.rs              # PlayerBackend trait + events
│               ├── macos_wkwebview.rs  # Lazy WKWebView (login + same-window playback)
│               ├── windows_webview2.rs # Stub for future Windows support
│               └── cef_helper.rs       # IPC contract for future Linux / fallback CEF
├── apps/
│   └── rustyroll-tauri/        # Tauri v2 desktop app (Netflix-inspired UI)
│       ├── src-tauri/          # Tauri commands & child WKWebView lifecycle
│       └── src/                # React 19 + TypeScript + Tailwind CSS v4 frontend
├── docs/
│   └── PLAYER_BACKEND_IPC.md   # Out-of-process CEF Helper JSON IPC spec
└── assets/                     # App icons (light/dark) & wordmark logo
```

### Cross-Platform Playback Plan

All playback goes through the `PlayerBackend` trait:

| Platform | Primary Backend | Fallback Backend | Idle Player Overhead |
| --- | --- | --- | --- |
| **macOS** | Lazy `WKWebView` (implemented) | Out-of-process `CEF Helper` (planned) | **0 MB** |
| **Windows** | Lazy `WebView2` (planned) | Out-of-process `CEF Helper` (planned) | **0 MB** |
| **Linux** | Out-of-process `CEF Helper` (planned) | — | **0 MB** when closed |

> Keeping CEF in a **separate helper process** guarantees it consumes **0 MB of RAM** on macOS and Windows unless the primary player fails or the user explicitly switches to fallback mode. See [docs/PLAYER_BACKEND_IPC.md](./docs/PLAYER_BACKEND_IPC.md) for the JSON IPC contract.

---

## Building from Source (macOS)

### Prerequisites
- macOS 13+ (Apple Silicon or Intel)
- Rust toolchain (`rustup`)
- Node.js 20+ & npm
- Xcode Command Line Tools

### Development
```bash
git clone https://github.com/amitskr/Rustyroll.git
cd Rustyroll/apps/rustyroll-tauri
npm install
npm run tauri:dev
```

### Production macOS `.app` Bundle
```bash
cd apps/rustyroll-tauri
npm run tauri:build -- --bundles app
```
The compiled bundle is output to `target/release/bundle/macos/Rustyroll.app`.

---

## Roadmap

- [x] macOS Cargo workspace (`rustyroll-core` + `rustyroll-tauri`)
- [x] Same-window Lazy `WKWebView` video-only playback
- [x] Auto-detecting Lazy Login `WKWebView`
- [x] Direct Crunchyroll catalog, search, watchlist, Continue Watching & Watch History
- [x] Multi-season episode selector with thumbnails
- [x] Custom dark/light macOS app icons & wordmark branding
- [ ] Windows Lazy `WebView2` backend
- [ ] Linux & fallback out-of-process `rustyroll-cef-helper` binary
- [ ] Optional pure-Rust UI crate (`iced` / `egui`) + in-app UI mode switcher
- [ ] Optional direct `AVPlayer` (FairPlay) macOS backend

---

## Disclaimer

Rustyroll is an **unofficial**, independent project and is not affiliated with, endorsed by, or sponsored by Crunchyroll, LLC. All trademarks and media belong to their respective owners. Use requires your own valid Crunchyroll account where applicable.

## License

Released under the [MIT License](./LICENSE).
