pub mod cef_helper;
pub mod macos_wkwebview;
pub mod windows_webview2;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::config::PlayerBackendKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerSessionKind {
    Login,
    Playback,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerRequest {
    pub kind: PlayerSessionKind,
    pub url: String,
    pub title: String,
    pub user_agent: String,
    pub hide_web_chrome: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PlayerEvent {
    Opened {
        kind: PlayerSessionKind,
        url: String,
    },
    Progress {
        url: String,
        title: String,
        position_seconds: f64,
        duration_seconds: f64,
    },
    AuthDetected {
        url: String,
    },
    Closed {
        kind: PlayerSessionKind,
    },
    Error {
        message: String,
    },
}

/// Platform-agnostic interface for Rustyroll's login and video playback engine.
///
/// Implementations:
/// - macOS primary: Lazy WKWebView (0 MB idle, FairPlay/HLS via Safari UA)
/// - Windows primary (future): Lazy WebView2
/// - Linux primary & optional macOS/Windows fallback (future): out-of-process CEF helper
pub trait PlayerBackend: Send + Sync {
    fn kind(&self) -> PlayerBackendKind;
    fn is_open(&self, kind: PlayerSessionKind) -> bool;
    fn open(&self, req: PlayerRequest) -> Result<()>;
    fn close(&self, kind: PlayerSessionKind) -> Result<()>;
}
