use std::sync::Mutex;
use std::time::Duration;

use rustyroll_core::crunchyroll_catalog::CrunchyrollCatalogClient;
use rustyroll_core::api::{CatalogItem, LiveEpisode, LiveFeedPayload};
use rustyroll_core::auth;
use rustyroll_core::config::{AppConfig, CRUNCHYROLL_LOGIN_URL};
use rustyroll_core::models::{AppSnapshot, PlayerStatus};
use rustyroll_core::player::macos_wkwebview::{
    LOGGED_IN_TITLE_MARKER, LOGIN_PROFILE_SCRIPT, LOGIN_WINDOW_LABEL, PLAYBACK_CLEAN_UI_SCRIPT,
    PLAYER_TOP_OFFSET_PX, PLAYER_WEBVIEW_LABEL, PROFILE_TITLE_PREFIX,
};
use rustyroll_core::store::LocalStore;
use tauri::webview::WebviewBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WebviewUrl,
    WebviewWindowBuilder, WindowEvent,
};

struct AppState {
    store: Mutex<LocalStore>,
    active_player_url: Mutex<Option<String>>,
    active_player_title: Mutex<Option<String>>,
    cached_etp_rt: Mutex<Option<String>>,
}

impl AppState {
    fn snapshot(&self, app: &AppHandle) -> AppSnapshot {
        let store = self.store.lock().expect("store mutex poisoned");
        let login_open = app.get_webview_window(LOGIN_WINDOW_LABEL).is_some();
        let player_open = app.get_webview(PLAYER_WEBVIEW_LABEL).is_some();
        let active_url = if player_open {
            self.active_player_url.lock().unwrap().clone()
        } else {
            None
        };
        let active_title = if player_open {
            self.active_player_title.lock().unwrap().clone()
        } else {
            None
        };

        AppSnapshot {
            config: store.config().clone(),
            session: store.session().clone(),
            player: PlayerStatus {
                active_backend: store.config().player_backend,
                login_webview_open: login_open,
                player_webview_open: player_open,
                active_url,
                active_title,
            },
            watchlist: store.watchlist().to_vec(),
            history: store.history().to_vec(),
        }
    }
}

fn emit_state_changed(app: &AppHandle) {
    let _ = app.emit("rustyroll://state-changed", ());
}

/// Prefer the live `etp_rt` cookie from an open WKWebView, falling back to the
/// in-memory or persisted copy captured during sign-in.
fn current_etp_rt(app: &AppHandle) -> Option<String> {
    if let Some(cookie) = read_etp_rt_from_webviews(app) {
        save_etp_rt(app, cookie.clone());
        return Some(cookie);
    }
    app.state::<AppState>()
        .cached_etp_rt
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
        .or_else(load_persisted_etp_rt)
}

fn catalog_client(app: &AppHandle) -> CrunchyrollCatalogClient {
    let ua = app
        .state::<AppState>()
        .store
        .lock()
        .map(|store| store.config().safari_user_agent.clone())
        .unwrap_or_default();
    let etp_rt = current_etp_rt(app);
    CrunchyrollCatalogClient::new(&ua).with_etp_rt(etp_rt.as_deref())
}

fn decode_profile_title(title: &str) -> Option<String> {
    let encoded = title.strip_prefix(PROFILE_TITLE_PREFIX)?;
    let decoded = percent_decode(encoded);
    let trimmed = decoded.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn save_account_label(app: &AppHandle, name: String) {
    let state = app.state::<AppState>();
    let mut store = match state.store.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut session = store.session().clone();
    session.signed_in = true;
    session.account_label = Some(name);
    let _ = store.set_session(session);
    drop(store);
    emit_state_changed(app);
}

fn sync_player_bounds(app: &AppHandle) {
    let Some(main_win) = app.get_window("main") else {
        return;
    };
    let Some(player_wv) = app.get_webview(PLAYER_WEBVIEW_LABEL) else {
        return;
    };
    let Ok(inner_size) = main_win.inner_size() else {
        return;
    };
    let scale = main_win.scale_factor().unwrap_or(1.0);
    let logical_w = inner_size.width as f64 / scale;
    let logical_h = (inner_size.height as f64 / scale - PLAYER_TOP_OFFSET_PX).max(100.0);

    let _ = player_wv.set_position(LogicalPosition::new(0.0, PLAYER_TOP_OFFSET_PX));
    let _ = player_wv.set_size(LogicalSize::new(logical_w, logical_h));
}

fn token_file_path() -> Option<std::path::PathBuf> {
    let dir = dirs::data_local_dir()?.join("Rustyroll");
    Some(dir.join("etp_rt.token"))
}

fn load_persisted_etp_rt() -> Option<String> {
    let path = token_file_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn persist_etp_rt(value: &str) {
    let Some(path) = token_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::write(&path, value.trim()).is_ok() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
    }
}

fn clear_persisted_etp_rt() {
    if let Some(path) = token_file_path() {
        let _ = std::fs::remove_file(path);
    }
}

fn save_etp_rt(app: &AppHandle, value: String) {
    persist_etp_rt(&value);
    let state = app.state::<AppState>();
    if let Ok(mut guard) = state.cached_etp_rt.lock() {
        *guard = Some(value);
    };
}

fn read_etp_rt_from_webviews(app: &AppHandle) -> Option<String> {
    let probe_urls: Vec<tauri::Url> = [
        "https://www.crunchyroll.com/",
        "https://crunchyroll.com/",
        "https://sso.crunchyroll.com/",
    ]
    .iter()
    .filter_map(|s| s.parse().ok())
    .collect();

    let candidates: Vec<_> = [
        app.get_webview(LOGIN_WINDOW_LABEL),
        app.get_webview(PLAYER_WEBVIEW_LABEL),
        app.get_webview("main"),
    ]
    .into_iter()
    .flatten()
    .collect();

    for wv in candidates {
        for url in &probe_urls {
            if let Ok(cookies) = wv.cookies_for_url(url.clone()) {
                for c in cookies {
                    if c.name() == "etp_rt" && !c.value().is_empty() {
                        return Some(c.value().to_string());
                    }
                }
            }
        }
    }
    None
}

#[tauri::command]
async fn fetch_live_feed(app: AppHandle) -> Result<LiveFeedPayload, String> {
    let client = catalog_client(&app);
    let payload = client
        .fetch_home_catalog()
        .await
        .map_err(|e| {
            eprintln!("[rustyroll] Crunchyroll catalog fetch failed: {e}");
            e.to_string()
        })?;

    eprintln!(
        "[rustyroll] Crunchyroll catalog loaded: sections={}, continue_watching={}",
        payload.sections.len(),
        payload.continue_watching.len()
    );
    emit_state_changed(&app);
    Ok(payload)
}

#[tauri::command]
async fn search_catalog(app: AppHandle, query: String) -> Result<Vec<CatalogItem>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let client = catalog_client(&app);
    client.search(trimmed).await.map_err(|e| {
        eprintln!("[rustyroll] Crunchyroll search failed: {e}");
        e.to_string()
    })
}

#[tauri::command]
async fn fetch_series_episodes(app: AppHandle, series_id: String) -> Result<Vec<LiveEpisode>, String> {
    let client = catalog_client(&app);
    client.fetch_episodes(&series_id).await.map_err(|e| {
        eprintln!("[rustyroll] Crunchyroll fetch_episodes failed: {e}");
        e.to_string()
    })
}

#[tauri::command]
fn set_account_label(
    app: AppHandle,
    state: State<'_, AppState>,
    label: String,
) -> Result<AppSnapshot, String> {
    let trimmed = label.trim();
    if !trimmed.is_empty() {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        let mut session = store.session().clone();
        session.account_label = Some(trimmed.to_string());
        store.set_session(session).map_err(|e| e.to_string())?;
    }
    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

#[tauri::command]
fn get_snapshot(app: AppHandle, state: State<'_, AppState>) -> AppSnapshot {
    state.snapshot(&app)
}

#[tauri::command]
fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<AppSnapshot, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.set_config(config).map_err(|e| e.to_string())?;
    }
    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

fn close_login_on_main_thread(app: &AppHandle) {
    let app_clone = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(win) = app_clone.get_webview_window(LOGIN_WINDOW_LABEL) {
            if win.close().is_err() {
                let _ = win.destroy();
            }
        }
        emit_state_changed(&app_clone);
    });
}

fn finish_login(app: &AppHandle, last_url: String, account_label: Option<String>, cookie_names: Vec<String>) {
    let auto_destroy = {
        let state = app.state::<AppState>();
        let mut store = match state.store.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        let existing_label = store
            .session()
            .account_label
            .clone()
            .filter(|l| l != "Crunchyroll" && l != "Crunchyroll Account" && !l.is_empty());
        let label = account_label.or(existing_label);
        let session = auth::mark_session_active(last_url, label, cookie_names);
        let _ = store.set_session(session);
        store.config().auto_destroy_login_webview
    };

    if auto_destroy {
        close_login_on_main_thread(app);
    } else {
        emit_state_changed(app);
    }
}

fn is_auth_url(url: &str) -> bool {
    url.contains("/login")
        || url.contains("sso.crunchyroll.com")
        || url.contains("/signin")
        || url.contains("/welcome")
}

/// Lazily spawns a dedicated WKWebView window pointed at Crunchyroll's real
/// login page. Detects login via cookies AND DOM avatar marker, captures the
/// user's profile name, and closes the popup on the main thread.
#[tauri::command]
fn open_login_webview(app: AppHandle, state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    if let Some(existing) = app.get_webview_window(LOGIN_WINDOW_LABEL) {
        let _ = existing.set_focus();
        return Ok(state.snapshot(&app));
    }

    let user_agent = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.config().safari_user_agent.clone()
    };

    let url: tauri::Url = CRUNCHYROLL_LOGIN_URL
        .parse()
        .map_err(|e| format!("Invalid login URL: {e}"))?;

    let handle = app.clone();
    let handle_nav = app.clone();
    let handle_title = app.clone();
    let window = WebviewWindowBuilder::new(&app, LOGIN_WINDOW_LABEL, WebviewUrl::External(url))
        .title("Sign in to Crunchyroll — Rustyroll")
        .inner_size(480.0, 720.0)
        .min_inner_size(420.0, 560.0)
        .center()
        .user_agent(&user_agent)
        .initialization_script(LOGIN_PROFILE_SCRIPT)
        .on_navigation(move |nav_url| {
            let url_str = nav_url.as_str().to_string();
            let _ = handle_nav.emit("rustyroll://login-nav", url_str);
            true
        })
        .on_document_title_changed(move |_win, title| {
            if let Some(name) = decode_profile_title(&title) {
                eprintln!("[rustyroll] Captured profile name: {name}");
                save_account_label(&handle_title, name.clone());
                finish_login(
                    &handle_title,
                    "https://www.crunchyroll.com/".to_string(),
                    Some(name),
                    vec!["dom_profile_verified".to_string()],
                );
            } else if title == LOGGED_IN_TITLE_MARKER {
                eprintln!("[rustyroll] Detected logged-in DOM marker, closing login popup");
                finish_login(
                    &handle_title,
                    "https://www.crunchyroll.com/".to_string(),
                    None,
                    vec!["dom_avatar_verified".to_string()],
                );
            }
        })
        .build()
        .map_err(|e| format!("Failed to open login WKWebView: {e}"))?;

    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            emit_state_changed(&handle);
        }
    });

    // Backup poller: checks both www/root/sso cookie jars AND URL redirect.
    let poll_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let probe_urls: Vec<tauri::Url> = [
            "https://www.crunchyroll.com/",
            "https://crunchyroll.com/",
            "https://sso.crunchyroll.com/",
        ]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();

        let mut saw_home_ticks: u32 = 0;
        for _ in 0..300 {
            tokio::time::sleep(Duration::from_millis(750)).await;

            let Some(login_win) = poll_app.get_webview_window(LOGIN_WINDOW_LABEL) else {
                break;
            };

            let current_url = match login_win.url() {
                Ok(u) => u.as_str().to_string(),
                Err(_) => continue,
            };

            if is_auth_url(&current_url) {
                saw_home_ticks = 0;
                continue;
            }

            let mut cookie_names: Vec<String> = Vec::new();
            for u in &probe_urls {
                if let Ok(cookies) = login_win.cookies_for_url(u.clone()) {
                    for c in cookies {
                        let name = c.name().to_string();
                        if name == "etp_rt" && !c.value().is_empty() {
                            save_etp_rt(&poll_app, c.value().to_string());
                        }
                        if !cookie_names.contains(&name) {
                            cookie_names.push(name);
                        }
                    }
                }
            }

            let has_session_cookie = cookie_names
                .iter()
                .any(|n| n == "etp_rt" || n == "c_userid" || n == "etp_rt_exp" || n == "etp_rt_v2");

            saw_home_ticks += 1;

            // Once redirected onto crunchyroll.com (away from /login & sso.),
            // wait ~2.2s so LOGIN_PROFILE_SCRIPT can grab the display name, then
            // close the popup if we saw session cookies OR stayed on home.
            if has_session_cookie && saw_home_ticks >= 3 {
                eprintln!("[rustyroll] Session cookie detected on {current_url}, closing login popup");
                finish_login(&poll_app, current_url, None, cookie_names);
                break;
            }
            if current_url.contains("crunchyroll.com") && saw_home_ticks >= 6 {
                eprintln!("[rustyroll] Redirected to {current_url} post-login, closing login popup");
                finish_login(&poll_app, current_url, None, cookie_names);
                break;
            }
        }
    });

    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

#[tauri::command]
fn close_login_webview(app: AppHandle, state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    if let Some(win) = app.get_webview_window(LOGIN_WINDOW_LABEL) {
        let _ = win.destroy();
    }
    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

#[tauri::command]
fn confirm_signed_in(
    app: AppHandle,
    state: State<'_, AppState>,
    last_url: Option<String>,
    account_label: Option<String>,
) -> Result<AppSnapshot, String> {
    let auto_destroy = {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        let keep_label = store
            .session()
            .account_label
            .clone()
            .filter(|l| l != "Crunchyroll" && l != "Crunchyroll Account")
            .or(account_label);
        let session = auth::mark_session_active(
            last_url.unwrap_or_else(|| "https://www.crunchyroll.com/".to_string()),
            keep_label,
            vec!["wkwebview_session_store".to_string()],
        );
        store.set_session(session).map_err(|e| e.to_string())?;
        store.config().auto_destroy_login_webview
    };

    if auto_destroy {
        if let Some(win) = app.get_webview_window(LOGIN_WINDOW_LABEL) {
            let _ = win.destroy();
        }
    }

    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

#[tauri::command]
fn sign_out(app: AppHandle, state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    clear_persisted_etp_rt();
    if let Ok(mut guard) = state.cached_etp_rt.lock() {
        *guard = None;
    }
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .set_session(auth::clear_session())
            .map_err(|e| e.to_string())?;
    }
    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

/// Lazily mounts a child playback WKWebView INSIDE the main window (below the
/// 64px Rustyroll top bar). Auto-skips series pages straight into the video and
/// hides surrounding Crunchyroll chrome.
#[tauri::command]
fn open_player_webview(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    title: String,
) -> Result<AppSnapshot, String> {
    if !auth::is_crunchyroll_url(&url) {
        return Err("Please enter a valid https://www.crunchyroll.com/... URL".to_string());
    }

    let main_win = app
        .get_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    // Destroy any existing child playback WebView before creating a new one.
    if let Some(existing) = app.get_webview(PLAYER_WEBVIEW_LABEL) {
        let _ = existing.close();
    }

    let (user_agent, hide_chrome, need_profile_name) = {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        let _ = store.record_history(title.clone(), url.clone(), 0.0, 0.0);
        let need_name = store
            .session()
            .account_label
            .as_deref()
            .map(|l| l == "Crunchyroll" || l == "Crunchyroll Account" || l.is_empty())
            .unwrap_or(true);
        (
            store.config().safari_user_agent.clone(),
            store.config().hide_web_chrome_on_playback,
            need_name,
        )
    };

    let parsed: tauri::Url = url
        .parse()
        .map_err(|e| format!("Invalid URL: {e}"))?;

    let handle_title = app.clone();
    let mut builder = WebviewBuilder::new(PLAYER_WEBVIEW_LABEL, WebviewUrl::External(parsed))
        .background_color(tauri::window::Color(0, 0, 0, 255))
        .user_agent(&user_agent)
        .on_document_title_changed(move |_wv, doc_title| {
            if let Some(name) = decode_profile_title(&doc_title) {
                save_account_label(&handle_title, name);
            }
        });

    if hide_chrome {
        builder = builder.initialization_script(PLAYBACK_CLEAN_UI_SCRIPT);
    }

    if need_profile_name {
        builder = builder.initialization_script(LOGIN_PROFILE_SCRIPT);
    }

    let inner_size = main_win.inner_size().map_err(|e| e.to_string())?;
    let scale = main_win.scale_factor().unwrap_or(1.0);
    let logical_w = inner_size.width as f64 / scale;
    let logical_h = (inner_size.height as f64 / scale - PLAYER_TOP_OFFSET_PX).max(100.0);

    main_win
        .add_child(
            builder,
            LogicalPosition::new(0.0, PLAYER_TOP_OFFSET_PX),
            LogicalSize::new(logical_w, logical_h),
        )
        .map_err(|e| format!("Failed to mount embedded playback WKWebView: {e}"))?;

    *state.active_player_url.lock().unwrap() = Some(url);
    *state.active_player_title.lock().unwrap() = Some(title);

    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

/// Immediately closes/destroys the embedded child playback WKWebView so macOS
/// frees its memory and returns directly to Rustyroll's browsing view.
#[tauri::command]
fn close_player_webview(app: AppHandle, state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    if let Some(wv) = app.get_webview(PLAYER_WEBVIEW_LABEL) {
        let _ = wv.close();
    }
    *state.active_player_url.lock().unwrap() = None;
    *state.active_player_title.lock().unwrap() = None;
    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

#[tauri::command]
fn toggle_watchlist(
    app: AppHandle,
    state: State<'_, AppState>,
    series_id: String,
    title: String,
    url: String,
) -> Result<AppSnapshot, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .toggle_watchlist(series_id, title, url)
            .map_err(|e| e.to_string())?;
    }
    emit_state_changed(&app);
    Ok(state.snapshot(&app))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = LocalStore::open_default().expect("Failed to initialize Rustyroll LocalStore");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            store: Mutex::new(store),
            active_player_url: Mutex::new(None),
            active_player_title: Mutex::new(None),
            cached_etp_rt: Mutex::new(load_persisted_etp_rt()),
        })
        .setup(|app| {
            if let Some(main_win) = app.get_window("main") {
                let handle = app.handle().clone();
                main_win.on_window_event(move |event| {
                    if matches!(event, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
                        sync_player_bounds(&handle);
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            update_config,
            open_login_webview,
            close_login_webview,
            confirm_signed_in,
            sign_out,
            open_player_webview,
            close_player_webview,
            toggle_watchlist,
            fetch_live_feed,
            search_catalog,
            fetch_series_episodes,
            set_account_label,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Rustyroll");
}
