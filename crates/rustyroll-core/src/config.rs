use serde::{Deserialize, Serialize};

/// Modern macOS Safari User-Agent so Crunchyroll serves FairPlay/HLS
/// inside WKWebView instead of demanding Widevine/DASH.
pub const DEFAULT_MACOS_SAFARI_UA: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.2 Safari/605.1.15";

pub const CRUNCHYROLL_LOGIN_URL: &str = "https://www.crunchyroll.com/login";
pub const CRUNCHYROLL_HOME_URL: &str = "https://www.crunchyroll.com/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiMode {
    /// Tauri v2 HTML/CSS/TS Netflix-inspired interface (default for Milestone 1)
    WebTauri,
    /// Future pure-Rust UI (iced / egui) sharing rustyroll-core
    NativeRust,
}

impl Default for UiMode {
    fn default() -> Self {
        Self::WebTauri
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerBackendKind {
    /// Lazy WKWebView spawned only for login / playback on macOS (0 MB idle overhead)
    MacosWkWebView,
    /// Future: Lazy WebView2 on Windows
    WindowsWebView2,
    /// Future: Out-of-process CEF (Chromium) helper for Linux or fallback on macOS/Windows
    CefHelper,
}

impl PlayerBackendKind {
    pub fn platform_default() -> Self {
        #[cfg(target_os = "macos")]
        {
            Self::MacosWkWebView
        }
        #[cfg(target_os = "windows")]
        {
            Self::WindowsWebView2
        }
        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        {
            Self::CefHelper
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::MacosWkWebView => "Lazy WKWebView (macOS FairPlay)",
            Self::WindowsWebView2 => "Lazy WebView2 (Windows)",
            Self::CefHelper => "CEF Helper (Chromium Fallback)",
        }
    }
}

impl Default for PlayerBackendKind {
    fn default() -> Self {
        Self::platform_default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub ui_mode: UiMode,
    pub player_backend: PlayerBackendKind,
    pub safari_user_agent: String,
    pub hide_web_chrome_on_playback: bool,
    pub auto_destroy_login_webview: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ui_mode: UiMode::default(),
            player_backend: PlayerBackendKind::default(),
            safari_user_agent: DEFAULT_MACOS_SAFARI_UA.to_string(),
            hide_web_chrome_on_playback: true,
            auto_destroy_login_webview: true,
        }
    }
}
