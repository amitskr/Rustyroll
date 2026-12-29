/// Helpers and injected scripts for the macOS Lazy WKWebView backend.
///
/// The actual WebView lifecycle runs inside the Tauri v2 host (`apps/rustyroll-tauri/src-tauri`)
/// because Tauri owns the main-thread AppKit event loop on macOS.

pub const LOGIN_WINDOW_LABEL: &str = "rustyroll-login";
pub const PLAYER_WEBVIEW_LABEL: &str = "rustyroll-player";
pub const PLAYER_TOP_OFFSET_PX: f64 = 64.0;
pub const PROFILE_TITLE_PREFIX: &str = "__RR_USER__:";
pub const LOGGED_IN_TITLE_MARKER: &str = "__RR_LOGGED_IN__";

/// Reads the signed-in user's Crunchyroll profile name (without storing passwords
/// or exposing Tauri IPC to external pages) and passes it to Rust via a guarded
/// `document.title` prefix that Rust intercepts and strips immediately.
pub const LOGIN_PROFILE_SCRIPT: &str = r#"
(() => {
  if (window.__rustyrollProfileProbe) return;
  window.__rustyrollProfileProbe = true;

  const report = (raw) => {
    const name = (raw || '').trim();
    if (!name || name.length > 48) return false;
    const lowered = name.toLowerCase();
    if (['account', 'profile', 'login', 'sign in', 'crunchyroll', 'open menu', 'menu', 'user menu'].includes(lowered)) {
      return false;
    }
    if (window.__rustyrollReportedName === name) return true;
    window.__rustyrollReportedName = name;
    document.title = '__RR_USER__:' + encodeURIComponent(name);
    return true;
  };

  const scanStorage = () => {
    try {
      for (const store of [window.localStorage, window.sessionStorage]) {
        for (let i = 0; i < store.length; i++) {
          const key = store.key(i) || '';
          const val = store.getItem(key) || '';
          if (!val || val.length > 20000 || (!val.startsWith('{') && !val.startsWith('['))) continue;
          try {
            const parsed = JSON.parse(val);
            const candidate =
              parsed?.profile_name ||
              parsed?.profile?.profile_name ||
              parsed?.data?.profile_name;
            if (typeof candidate === 'string' && report(candidate)) return true;
          } catch (_) {}
        }
      }
    } catch (_) {}
    return false;
  };

  const scanDom = () => {
    // 1. Account avatar / menu button aria-label or alt text
    const selectors = [
      '[data-t="user-profile-name"]',
      '[data-t="account-name"]',
      '[class*="erc-account-menu"] [class*="name"]',
      '[class*="profile-name"]',
      '[class*="erc-user-avatar"] img[alt]',
      'header img[alt][class*="avatar"]',
    ];
    for (const sel of selectors) {
      const el = document.querySelector(sel);
      if (!el) continue;
      const text = el.getAttribute('alt') || el.textContent || '';
      if (report(text)) return true;
    }

    // 2. Try opening account menu briefly if nothing found on page
    const menuBtn = document.querySelector(
      '[data-t="user-menu-button"], [class*="erc-user-menu-button"], [class*="erc-user-avatar"], button[aria-label*="Account" i], button[aria-label*="Profile" i]'
    );
    if (menuBtn) {
      if (!window.__rustyrollOpenedMenu) {
        window.__rustyrollOpenedMenu = true;
        try {
          menuBtn.click();
          setTimeout(() => {
            const nameEl = document.querySelector(
              '[data-t="user-profile-name"], [class*="erc-user-menu"] h4, [class*="erc-user-menu"] [class*="name"], [class*="account-menu"] [class*="title"], [class*="erc-profile-item"] [class*="name"]'
            );
            if (nameEl && report(nameEl.textContent)) return;
            if (!window.__rustyrollReportedName && !window.__rustyrollReportedLogin) {
              window.__rustyrollReportedLogin = true;
              document.title = '__RR_LOGGED_IN__';
            }
          }, 400);
        } catch (_) {
          if (!window.__rustyrollReportedLogin) {
            window.__rustyrollReportedLogin = true;
            document.title = '__RR_LOGGED_IN__';
          }
        }
      }
      return false;
    }
    return false;
  };

  const tick = () => {
    if (location.pathname.includes('/login') || location.hostname.includes('sso.')) return;
    if (scanStorage()) return;
    scanDom();
  };

  let attempts = 0;
  const timer = setInterval(() => {
    attempts += 1;
    tick();
    if (window.__rustyrollReportedName || attempts > 20) {
      clearInterval(timer);
    }
  }, 500);
})();
"#;

/// Video-only playback script injected into the same-window child WKWebView.
///
/// 1. If opened on a `/series/...` page, automatically jumps straight to the
///    first `/watch/...` link (or clicks "Start Watching" / "Continue Watching")
///    so the user doesn't have to click Play a second time.
/// 2. On a `/watch/...` page, isolates the Crunchyroll/Vilos video player to
///    fill 100% of the embedded area and hides all other site UI elements.
pub const PLAYBACK_CLEAN_UI_SCRIPT: &str = r#"
(() => {
  if (window.__rustyrollCleanUiInstalled) return;
  window.__rustyrollCleanUiInstalled = true;

  const STYLE_ID = 'rustyroll-video-only-style';
  const VIDEO_ONLY_CSS = `
    html, body {
      background: #000000 !important;
      overflow: hidden !important;
      margin: 0 !important;
      padding: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
    }

    header,
    footer,
    nav,
    [data-t="header"],
    [class*="erc-large-header"],
    [class*="erc-footer"],
    [class*="erc-current-media-info"],
    [class*="erc-watch-episode-layout"] > :not([class*="video-player"]):not(.video-player-wrapper):not([class*="player"]),
    [class*="erc-next-episode"],
    [class*="comments"],
    [class*="erc-comments"],
    [class*="cookie-banner"],
    #onetrust-consent-sdk {
      display: none !important;
      visibility: hidden !important;
    }

    .video-player-wrapper,
    [data-t="vilos-player"],
    [class*="video-player-wrapper"],
    [class*="erc-watch-video-player"],
    iframe[src*="vilos"],
    iframe#player0,
    #player0,
    #vilos {
      position: fixed !important;
      inset: 0 !important;
      top: 0 !important;
      left: 0 !important;
      right: 0 !important;
      bottom: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
      max-width: 100vw !important;
      max-height: 100vh !important;
      z-index: 2147483647 !important;
      background: #000000 !important;
      border: 0 !important;
      margin: 0 !important;
      padding: 0 !important;
    }
  `;

  const applyVideoOnlyStyle = () => {
    if (!location.pathname.includes('/watch/')) {
      const existing = document.getElementById(STYLE_ID);
      if (existing) existing.remove();
      return;
    }
    if (!document.head) return;
    if (!document.getElementById(STYLE_ID)) {
      const style = document.createElement('style');
      style.id = STYLE_ID;
      style.textContent = VIDEO_ONLY_CSS;
      document.head.appendChild(style);
    }
    // Attempt gentle unmuted/normal autoplay trigger on the HTML5 video element
    const video = document.querySelector('video');
    if (video && video.paused) {
      video.play().catch(() => {});
    }
  };

  let autoStartedSeries = false;
  const maybeAutoStartSeries = () => {
    if (autoStartedSeries || !location.pathname.includes('/series/')) return;

    // Prefer a direct /watch/ link (cleanest, instant navigation)
    const watchLink = document.querySelector(
      'a[data-t="start-watching-btn"][href*="/watch/"], a[data-t="continue-watching-btn"][href*="/watch/"], a[href*="/watch/"]'
    );
    if (watchLink && watchLink.getAttribute('href')) {
      autoStartedSeries = true;
      window.location.href = watchLink.href;
      return;
    }

    // Fallback: click the "Start Watching" / "Continue Watching" button
    const buttons = Array.from(document.querySelectorAll('a, button'));
    const target = buttons.find((el) => {
      const txt = (el.textContent || '').trim().toLowerCase();
      return (
        txt.startsWith('start watching') ||
        txt.startsWith('continue watching') ||
        txt.startsWith('watch now') ||
        txt.startsWith('up next')
      );
    });
    if (target) {
      autoStartedSeries = true;
      target.click();
    }
  };

  // Light black overlay while redirecting from /series/... to /watch/...
  const applySeriesLoadingMask = () => {
    if (!location.pathname.includes('/series/') || !document.body) return;
    if (document.getElementById('rustyroll-series-mask')) return;
    const mask = document.createElement('div');
    mask.id = 'rustyroll-series-mask';
    mask.style.cssText =
      'position:fixed;inset:0;z-index:2147483646;background:#141414;color:#e5e5e5;display:flex;align-items:center;justify-content:center;font-family:-apple-system,system-ui,sans-serif;font-size:14px;';
    mask.textContent = 'Starting video…';
    document.body.appendChild(mask);
  };

  const runChecks = () => {
    if (location.pathname.includes('/watch/')) {
      const mask = document.getElementById('rustyroll-series-mask');
      if (mask) mask.remove();
      applyVideoOnlyStyle();
    } else if (location.pathname.includes('/series/')) {
      applySeriesLoadingMask();
      maybeAutoStartSeries();
    }
  };

  // Watch SPA route changes + async player mounts
  const observer = new MutationObserver(() => runChecks());
  const start = () => {
    runChecks();
    if (document.documentElement) {
      observer.observe(document.documentElement, { childList: true, subtree: true });
    }
    setInterval(runChecks, 500);
  };

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else {
    start();
  }
})();
"#;
