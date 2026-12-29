use chrono::Utc;

use crate::models::SessionInfo;

/// Lightweight helper for validating URLs and tracking session metadata
/// observed when the user signs in via the lazy WKWebView login flow.
/// Note: actual auth cookies stay inside the OS WebView cookie store so
/// Crunchyroll handles 2FA, passkeys, and anti-bot checks natively without
/// Rustyroll ever seeing or storing your password.
pub fn is_crunchyroll_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    trimmed.starts_with("https://www.crunchyroll.com")
        || trimmed.starts_with("https://crunchyroll.com")
        || trimmed.starts_with("http://localhost")
        || trimmed.starts_with("https://sso.crunchyroll.com")
}

pub fn mark_session_active(
    last_url: impl Into<String>,
    account_label: Option<String>,
    cookie_names: Vec<String>,
) -> SessionInfo {
    SessionInfo {
        signed_in: true,
        account_label: account_label.or_else(|| Some("Crunchyroll Account".to_string())),
        last_verified_url: Some(last_url.into()),
        cookie_names,
        updated_at: Some(Utc::now().to_rfc3339()),
    }
}

pub fn clear_session() -> SessionInfo {
    SessionInfo::default()
}
