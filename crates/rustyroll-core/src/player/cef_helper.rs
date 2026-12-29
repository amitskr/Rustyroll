use serde::{Deserialize, Serialize};

/// IPC contract for the future out-of-process CEF (Chromium) helper binary.
///
/// Keeping CEF in a separate helper process guarantees 0 MB of extra RAM on
/// macOS and Windows unless the user explicitly switches to the fallback or
/// the primary engine fails. On Linux, this helper serves as the primary
/// playback engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum CefHelperCommand {
    Open { url: String, title: String },
    Pause,
    Resume,
    Seek { position_seconds: f64 },
    Close,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum CefHelperEvent {
    Ready,
    Progress {
        position_seconds: f64,
        duration_seconds: f64,
    },
    Closed,
    Error {
        message: String,
    },
}
