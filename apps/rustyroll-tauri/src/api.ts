import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppConfig,
  AppSnapshot,
  LiveCatalogItem,
  LiveEpisode,
  LiveFeedPayload,
} from "./types";

export const api = {
  getSnapshot: () => invoke<AppSnapshot>("get_snapshot"),
  updateConfig: (config: AppConfig) =>
    invoke<AppSnapshot>("update_config", { config }),
  openLoginWebview: () => invoke<AppSnapshot>("open_login_webview"),
  closeLoginWebview: () => invoke<AppSnapshot>("close_login_webview"),
  confirmSignedIn: (lastUrl?: string, accountLabel?: string) =>
    invoke<AppSnapshot>("confirm_signed_in", { lastUrl, accountLabel }),
  signOut: () => invoke<AppSnapshot>("sign_out"),
  openPlayerWebview: (url: string, title: string) =>
    invoke<AppSnapshot>("open_player_webview", { url, title }),
  closePlayerWebview: () => invoke<AppSnapshot>("close_player_webview"),
  toggleWatchlist: (seriesId: string, title: string, url: string) =>
    invoke<AppSnapshot>("toggle_watchlist", { seriesId, title, url }),
  fetchLiveFeed: () => invoke<LiveFeedPayload>("fetch_live_feed"),
  searchCatalog: (query: string) =>
    invoke<LiveCatalogItem[]>("search_catalog", { query }),
  fetchSeriesEpisodes: (seriesId: string) =>
    invoke<LiveEpisode[]>("fetch_series_episodes", { seriesId }),
  setAccountLabel: (label: string) =>
    invoke<AppSnapshot>("set_account_label", { label }),
  onStateChanged: (handler: () => void): Promise<UnlistenFn> =>
    listen("rustyroll://state-changed", () => handler()),
  onLoginNav: (handler: (url: string) => void): Promise<UnlistenFn> =>
    listen<string>("rustyroll://login-nav", (event) => handler(event.payload)),
};
