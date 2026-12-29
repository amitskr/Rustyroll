export type UiMode = "web_tauri" | "native_rust";

export type PlayerBackendKind =
  | "macos_wk_web_view"
  | "windows_web_view2"
  | "cef_helper";

export interface AppConfig {
  ui_mode: UiMode;
  player_backend: PlayerBackendKind;
  safari_user_agent: string;
  hide_web_chrome_on_playback: boolean;
  auto_destroy_login_webview: boolean;
}

export interface SessionInfo {
  signed_in: boolean;
  account_label: string | null;
  last_verified_url: string | null;
  cookie_names: string[];
  updated_at: string | null;
}

export interface PlayerStatus {
  active_backend: PlayerBackendKind;
  login_webview_open: boolean;
  player_webview_open: boolean;
  active_url: string | null;
  active_title: string | null;
}

export interface WatchlistItem {
  series_id: string;
  title: string;
  url: string;
  added_at: string;
}

export interface HistoryEntry {
  id: string;
  title: string;
  url: string;
  progress_seconds: number;
  duration_seconds: number;
  updated_at: string;
}

export interface AppSnapshot {
  config: AppConfig;
  session: SessionInfo;
  player: PlayerStatus;
  watchlist: WatchlistItem[];
  history: HistoryEntry[];
}

export interface Episode {
  id: string;
  number: number;
  seasonNumber?: number;
  title: string;
  durationLabel: string;
  url: string;
  thumbnailUrl?: string;
  progressPercent?: number;
}

export interface Series {
  id: string;
  title: string;
  tagline: string;
  synopsis: string;
  year: number;
  rating: string;
  genres: string[];
  accentColor: string;
  backdropGradient: string;
  cardGradient: string;
  posterUrl?: string;
  backdropUrl?: string;
  episodeCount: number;
  crunchyrollUrl: string;
  isLive?: boolean;
  episodes: Episode[];
}

export interface LiveUserProfile {
  profile_name: string;
  username: string | null;
  avatar: string | null;
}

export interface LiveCatalogItem {
  id: string;
  title: string;
  subtitle: string | null;
  description: string;
  item_type: string;
  poster_url: string | null;
  backdrop_url: string | null;
  watch_url: string;
  series_id: string | null;
  episode_number: number | null;
  progress_percent: number | null;
  rating: string | null;
  year: number | null;
  genres: string[];
  episode_count: number | null;
}

export interface LiveCatalogSection {
  id: string;
  title: string;
  items: LiveCatalogItem[];
}

export interface LiveEpisode {
  id: string;
  season_number: number;
  episode_number: number;
  title: string;
  description: string;
  duration_minutes: number;
  thumbnail_url: string | null;
  watch_url: string;
}

export interface LiveFeedPayload {
  profile: LiveUserProfile | null;
  continue_watching: LiveCatalogItem[];
  sections: LiveCatalogSection[];
  watchlist: LiveCatalogItem[];
}
