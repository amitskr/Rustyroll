/// Placeholder for the future Windows Lazy WebView2 backend.
///
/// On Windows, WebView2 (Edge/Chromium-based) ships with the OS and supports
/// Widevine & PlayReady natively, allowing the same zero-idle-RAM lazy lifecycle
/// as macOS WKWebView.
pub const BACKEND_NOTES: &str = "Planned: Lazy WebView2 window spawned only during login/playback.";
