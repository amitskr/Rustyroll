import { useEffect, useMemo, useState } from "react";
import { Loader2, Play, RefreshCw } from "lucide-react";
import { api } from "./api";
import { CarouselRow } from "./components/CarouselRow";
import { HeroBanner } from "./components/HeroBanner";
import { SeriesModal } from "./components/SeriesModal";
import { SettingsView } from "./components/SettingsView";
import { TopNav, type NavTab } from "./components/TopNav";
import { CATALOG_SERIES } from "./data/catalog";
import type {
  AppSnapshot,
  Episode,
  HistoryEntry,
  LiveCatalogItem,
  LiveFeedPayload,
  Series,
} from "./types";

const FALLBACK_SNAPSHOT: AppSnapshot = {
  config: {
    ui_mode: "web_tauri",
    player_backend: "macos_wk_web_view",
    safari_user_agent: "",
    hide_web_chrome_on_playback: true,
    auto_destroy_login_webview: true,
  },
  session: {
    signed_in: false,
    account_label: null,
    last_verified_url: null,
    cookie_names: [],
    updated_at: null,
  },
  player: {
    active_backend: "macos_wk_web_view",
    login_webview_open: false,
    player_webview_open: false,
    active_url: null,
    active_title: null,
  },
  watchlist: [],
  history: [],
};

function toSeries(item: LiveCatalogItem): Series {
  return {
    id: item.series_id ?? item.id,
    title: item.title,
    tagline: item.subtitle ?? (item.episode_count ? `${item.episode_count} Episodes` : "Crunchyroll"),
    synopsis: item.description || "Stream directly inside Rustyroll with Lazy WKWebView.",
    year: item.year ?? 0,
    rating: item.rating ?? "NR",
    genres: item.genres,
    accentColor: "#f47521",
    backdropGradient: "linear-gradient(125deg, #18181b 0%, #27272a 60%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #27272a 0%, #18181b 100%)",
    posterUrl: item.poster_url ?? undefined,
    backdropUrl: item.backdrop_url ?? item.poster_url ?? undefined,
    episodeCount: item.episode_count ?? 1,
    crunchyrollUrl: item.watch_url,
    isLive: item.item_type !== "episode",
    episodes: [
      {
        id: item.id,
        number: item.episode_number ?? 1,
        title: item.subtitle ?? item.title,
        durationLabel: "24m",
        url: item.watch_url,
        progressPercent: item.progress_percent ?? undefined,
      },
    ],
  };
}

function historyToSeries(entry: HistoryEntry, catalog: Series[]): Series {
  const match =
    catalog.find((s) => s.crunchyrollUrl === entry.url) ??
    catalog.find((s) => s.title === entry.title);
  const [seriesTitle, episodeTitle] = entry.title.split(" · ");
  const progressPercent =
    entry.duration_seconds > 0
      ? Math.min(95, Math.max(1, (entry.progress_seconds / entry.duration_seconds) * 100))
      : undefined;

  return {
    id: match?.id ?? entry.id,
    title: match?.title ?? seriesTitle ?? entry.title,
    tagline: match?.tagline ?? episodeTitle ?? "Recently launched",
    synopsis:
      match?.synopsis ?? "Resume watching directly in Rustyroll's Lazy WKWebView.",
    year: match?.year ?? 0,
    rating: match?.rating ?? "NR",
    genres: match?.genres ?? ["Anime"],
    accentColor: "#f47521",
    backdropGradient: "linear-gradient(125deg, #18181b 0%, #27272a 60%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #27272a 0%, #18181b 100%)",
    posterUrl: match?.posterUrl,
    backdropUrl: match?.backdropUrl,
    episodeCount: match?.episodeCount ?? 1,
    crunchyrollUrl: entry.url,
    isLive: true,
    episodes: [
      {
        id: entry.id,
        number: 1,
        title: entry.title,
        durationLabel: "Resume",
        url: entry.url,
        progressPercent,
      },
    ],
  };
}

export default function App() {
  const [snapshot, setSnapshot] = useState<AppSnapshot>(FALLBACK_SNAPSHOT);
  const [liveFeed, setLiveFeed] = useState<LiveFeedPayload | null>(null);
  const [liveLoading, setLiveLoading] = useState(false);
  const [searchResults, setSearchResults] = useState<Series[] | null>(null);
  const [activeTab, setActiveTab] = useState<NavTab>("home");
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedSeries, setSelectedSeries] = useState<Series | null>(null);
  const [lastLoginNavUrl, setLastLoginNavUrl] = useState<string | null>(null);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  const loadLiveFeed = async (showErrors = false) => {
    setLiveLoading(true);
    try {
      const feed = await api.fetchLiveFeed();
      setLiveFeed(feed);
      setErrorBanner(null);
      api.getSnapshot().then(setSnapshot).catch(() => {});
    } catch (err) {
      if (showErrors) {
        setErrorBanner(typeof err === "string" ? err : String(err));
      }
    } finally {
      setLiveLoading(false);
    }
  };

  // Load the live Crunchyroll catalog on startup automatically (no login required!)
  useEffect(() => {
    let unlistenState: (() => void) | undefined;
    let unlistenNav: (() => void) | undefined;

    loadLiveFeed(true);

    api
      .getSnapshot()
      .then(setSnapshot)
      .catch(() => {});

    api
      .onStateChanged(() => {
        api.getSnapshot().then(setSnapshot).catch(() => {});
      })
      .then((fn) => {
        unlistenState = fn;
      })
      .catch(() => {});

    api
      .onLoginNav((url) => {
        setLastLoginNavUrl(url);
      })
      .then((fn) => {
        unlistenNav = fn;
      })
      .catch(() => {});

    return () => {
      unlistenState?.();
      unlistenNav?.();
    };
  }, []);

  // Keyboard shortcuts: Esc closes modal or destroys active playback WKWebView.
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (selectedSeries) {
          setSelectedSeries(null);
        } else if (snapshot.player.player_webview_open) {
          runAction(() => api.closePlayerWebview());
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selectedSeries, snapshot.player.player_webview_open]);

  // Debounced live Crunchyroll search (works even before signing in!)
  useEffect(() => {
    const q = searchQuery.trim();
    if (!q) {
      setSearchResults(null);
      return;
    }
    const timer = setTimeout(() => {
      api
        .searchCatalog(q)
        .then((items) => setSearchResults(items.map(toSeries)))
        .catch(() => setSearchResults(null));
    }, 300);
    return () => clearTimeout(timer);
  }, [searchQuery]);

  const watchlistIds = useMemo(
    () => new Set(snapshot.watchlist.map((w) => w.series_id)),
    [snapshot.watchlist]
  );

  const liveContinue = useMemo(
    () => liveFeed?.continue_watching.map(toSeries) ?? [],
    [liveFeed]
  );
  const liveSections = useMemo(
    () =>
      liveFeed?.sections
        .filter((sec) => !sec.id.toLowerCase().includes("continue"))
        .map((sec) => ({
          id: sec.id,
          title: sec.title,
          items: sec.items.map(toSeries),
        })) ?? [],
    [liveFeed]
  );
  const liveWatchlist = useMemo(
    () => liveFeed?.watchlist.map(toSeries) ?? [],
    [liveFeed]
  );

  const catalogPool = useMemo(
    () => liveSections.flatMap((sec) => sec.items),
    [liveSections]
  );
  const localContinue = useMemo(
    () =>
      snapshot.history
        .slice(0, 12)
        .map((entry) => historyToSeries(entry, catalogPool)),
    [snapshot.history, catalogPool]
  );

  // Always put the user's own Continue Watching first (Crunchyroll watch
  // history when signed in, otherwise locally launched episodes), and only
  // fall back to featured picks when there is nothing to resume.
  const hasContinueWatching = liveContinue.length > 0 || localContinue.length > 0;
  const allHistoryItems =
    liveContinue.length > 0
      ? liveContinue
      : localContinue.length > 0
        ? localContinue
        : [];
  const continueWatching =
    allHistoryItems.length > 0
      ? allHistoryItems.slice(0, 8)
      : liveSections[0]?.items.slice(0, 8) ?? CATALOG_SERIES.slice(0, 4);
  const featured = continueWatching[0] ?? CATALOG_SERIES[0];

  const filteredSeries = useMemo(() => {
    if (searchResults !== null) return searchResults;
    const q = searchQuery.trim().toLowerCase();
    if (!q) return CATALOG_SERIES;
    return CATALOG_SERIES.filter(
      (s) =>
        s.title.toLowerCase().includes(q) ||
        s.genres.some((g) => g.toLowerCase().includes(q)) ||
        s.synopsis.toLowerCase().includes(q)
    );
  }, [searchQuery, searchResults]);

  const myListSeries = useMemo(() => {
    if (liveWatchlist.length > 0) return liveWatchlist;
    const pool = new Map<string, Series>();
    for (const s of CATALOG_SERIES) pool.set(s.id, s);
    for (const sec of liveSections) {
      for (const s of sec.items) pool.set(s.id, s);
    }
    if (searchResults) {
      for (const s of searchResults) pool.set(s.id, s);
    }
    return snapshot.watchlist
      .map((w) => {
        const found = pool.get(w.series_id);
        if (found) return found;
        return {
          id: w.series_id,
          title: w.title,
          tagline: "Saved in My List",
          synopsis: "Open to play directly in Rustyroll's Lazy WKWebView.",
          year: 0,
          rating: "NR",
          genres: ["Anime"],
          accentColor: "#f47521",
          backdropGradient: "linear-gradient(125deg, #18181b 0%, #27272a 60%, #141414 100%)",
          cardGradient: "linear-gradient(145deg, #27272a 0%, #18181b 100%)",
          episodeCount: 1,
          crunchyrollUrl: w.url,
          isLive: true,
          episodes: [
            {
              id: w.series_id,
              number: 1,
              title: w.title,
              durationLabel: "Play",
              url: w.url,
            },
          ],
        } as Series;
      });
  }, [liveWatchlist, liveSections, searchResults, snapshot.watchlist]);

  const runAction = async (fn: () => Promise<AppSnapshot>) => {
    setErrorBanner(null);
    try {
      const next = await fn();
      setSnapshot(next);
    } catch (err) {
      setErrorBanner(typeof err === "string" ? err : String(err));
    }
  };

  const handlePlay = (series: Series, episode?: Episode) => {
    const targetUrl = episode?.url ?? series.crunchyrollUrl;
    const label = episode
      ? `${series.title} · Ep ${episode.number}`
      : series.title;
    runAction(() => api.openPlayerWebview(targetUrl, label));
  };

  const handleToggleWatchlist = (series: Series) => {
    runAction(() =>
      api.toggleWatchlist(series.id, series.title, series.crunchyrollUrl)
    );
  };

  const handleToggleCleanChrome = (enabled: boolean) => {
    runAction(() =>
      api.updateConfig({
        ...snapshot.config,
        hide_web_chrome_on_playback: enabled,
      })
    );
  };

  return (
    <div className="min-h-screen bg-[#141414] text-white">
      <TopNav
        activeTab={activeTab}
        onTabChange={setActiveTab}
        searchQuery={searchQuery}
        onSearchChange={setSearchQuery}
        session={snapshot.session}
        player={snapshot.player}
        onOpenLogin={() => runAction(() => api.openLoginWebview())}
        onClosePlayer={() => runAction(() => api.closePlayerWebview())}
        onConfirmLogin={() =>
          runAction(() =>
            api.confirmSignedIn(lastLoginNavUrl ?? undefined, "Crunchyroll")
          )
        }
      />

      {errorBanner && (
        <div className="fixed bottom-5 right-5 z-50 max-w-md rounded-lg border border-red-400/40 bg-red-950/90 px-4 py-3 text-xs text-red-100 shadow-2xl backdrop-blur">
          <div className="flex items-start justify-between gap-3">
            <span>{errorBanner}</span>
            <button
              onClick={() => setErrorBanner(null)}
              className="cursor-pointer font-bold text-red-200 hover:text-white"
            >
              ×
            </button>
          </div>
        </div>
      )}

      {activeTab === "home" && (
        <main className="pb-16">
          {searchQuery.trim() ? (
            <div className="space-y-6 px-12 pt-24">
              <h1 className="text-2xl font-bold">
                Results for &ldquo;{searchQuery}&rdquo;
              </h1>
              {filteredSeries.length === 0 ? (
                <p className="text-sm text-neutral-400">
                  No matching series found.
                </p>
              ) : (
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                  {filteredSeries.map((series) => (
                    <div
                      key={series.id}
                      onClick={() => setSelectedSeries(series)}
                      className="relative h-40 cursor-pointer overflow-hidden rounded-lg p-5 transition hover:scale-[1.02]"
                      style={{ background: series.cardGradient }}
                    >
                      {(series.backdropUrl || series.posterUrl) && (
                        <>
                          <img
                            src={series.backdropUrl || series.posterUrl}
                            alt={series.title}
                            className="pointer-events-none absolute inset-0 h-full w-full object-cover"
                          />
                          <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/85 via-black/30 to-transparent" />
                        </>
                      )}
                      <div className="relative z-10 flex h-full flex-col justify-end">
                        <h3 className="text-lg font-extrabold">{series.title}</h3>
                        <p className="mt-1 text-xs text-neutral-200/80 line-clamp-2">
                          {series.synopsis}
                        </p>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          ) : (
            <>
              <HeroBanner
                series={featured}
                inWatchlist={watchlistIds.has(featured.id)}
                onPlay={(s) => handlePlay(s, s.episodes[0])}
                onMoreInfo={(s) => setSelectedSeries(s)}
                onToggleWatchlist={handleToggleWatchlist}
              />

              <div className="-mt-12 relative z-20 space-y-10">
                <div className="flex items-center justify-between px-12 text-xs text-neutral-400">
                    <span>
                      {liveFeed
                        ? "Live catalog powered by Crunchyroll · Playback via Lazy WKWebView"
                        : liveLoading
                          ? "Loading live anime catalog from Crunchyroll…"
                          : "Click Sync Feed to load live anime catalog"}
                    </span>
                    <button
                      onClick={() => loadLiveFeed(true)}
                      disabled={liveLoading}
                      className="cursor-pointer flex items-center gap-1.5 rounded-full bg-white/10 px-3 py-1 text-xs font-medium text-white hover:bg-white/20 transition disabled:opacity-50"
                    >
                      {liveLoading ? (
                        <Loader2 className="h-3 w-3 animate-spin" />
                      ) : (
                        <RefreshCw className="h-3 w-3" />
                      )}
                      Sync Feed
                    </button>
                  </div>

                <CarouselRow
                  title={hasContinueWatching ? "Continue Watching" : "Featured Picks"}
                  items={continueWatching}
                  showProgress={hasContinueWatching}
                  onViewMore={
                    hasContinueWatching ? () => setActiveTab("history") : undefined
                  }
                  viewMoreLabel="View History"
                  onPlay={(s) => handlePlay(s, s.episodes[0])}
                  onSelect={(s) => setSelectedSeries(s)}
                />

                {liveSections.length > 0 ? (
                  liveSections.map((sec) => (
                    <CarouselRow
                      key={sec.id}
                      title={sec.title}
                      items={sec.items}
                      onPlay={(s) => handlePlay(s, s.episodes[0])}
                      onSelect={(s) => setSelectedSeries(s)}
                    />
                  ))
                ) : (
                  <CarouselRow
                    title="Trending on Crunchyroll"
                    items={[...CATALOG_SERIES].reverse()}
                    onPlay={(s) => handlePlay(s, s.episodes[0])}
                    onSelect={(s) => setSelectedSeries(s)}
                  />
                )}
              </div>
            </>
          )}
        </main>
      )}

      {activeTab === "mylist" && (
        <main className="space-y-8 px-12 pb-16 pt-24">
          <div className="space-y-1">
            <h1 className="text-3xl font-extrabold tracking-tight">My List</h1>
            <p className="text-sm text-neutral-400">
              {liveWatchlist.length > 0
                ? "Synced directly from your Crunchyroll Watchlist."
                : "Saved series and recent Lazy WKWebView launches."}
            </p>
          </div>

          {myListSeries.length === 0 ? (
            <div className="rounded-xl border border-dashed border-white/15 bg-white/[0.02] p-10 text-center text-sm text-neutral-400">
              Your list is empty. Click <span className="text-white">+ My List</span> on any title to save it here.
            </div>
          ) : (
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
              {myListSeries.map((series) => (
                <div
                  key={series.id}
                  onClick={() => setSelectedSeries(series)}
                  className="group relative flex h-40 cursor-pointer flex-col justify-between overflow-hidden rounded-lg p-5 transition hover:scale-[1.02]"
                  style={{ background: series.cardGradient }}
                >
                  {(series.backdropUrl || series.posterUrl) && (
                    <>
                      <img
                        src={series.backdropUrl || series.posterUrl}
                        alt={series.title}
                        className="pointer-events-none absolute inset-0 h-full w-full object-cover"
                      />
                      <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/85 via-black/30 to-transparent" />
                    </>
                  )}
                  <div className="relative z-10 text-xs font-semibold text-neutral-200/80">
                    {series.genres.join(" · ") || series.tagline}
                  </div>
                  <div className="relative z-10 flex items-end justify-between">
                    <h3 className="text-lg font-extrabold">{series.title}</h3>
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handlePlay(series, series.episodes[0]);
                      }}
                      className="cursor-pointer flex h-9 w-9 items-center justify-center rounded-full bg-white text-black shadow-lg"
                    >
                      <Play className="h-4 w-4 fill-black ml-0.5" />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}

          {snapshot.history.length > 0 && (
            <div className="space-y-3 pt-4">
              <h2 className="text-lg font-bold">Recently Launched</h2>
              <div className="divide-y divide-white/10 rounded-xl border border-white/10 bg-[#1c1c1c]">
                {snapshot.history.slice(0, 10).map((entry) => (
                  <div
                    key={entry.id}
                    className="flex items-center justify-between gap-4 px-5 py-3.5"
                  >
                    <div className="min-w-0">
                      <div className="truncate text-sm font-semibold text-white">
                        {entry.title}
                      </div>
                      <div className="truncate text-xs text-neutral-400">
                        {entry.url}
                      </div>
                    </div>
                    <button
                      onClick={() =>
                        runAction(() =>
                          api.openPlayerWebview(entry.url, entry.title)
                        )
                      }
                      className="cursor-pointer flex items-center gap-1.5 rounded-md bg-white/10 px-3 py-1.5 text-xs font-medium text-white hover:bg-white/20 transition"
                    >
                      <Play className="h-3 w-3 fill-white" />
                      Resume
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}
        </main>
      )}

      {activeTab === "history" && (
        <main className="space-y-8 px-12 pb-16 pt-24">
          <div className="flex flex-wrap items-end justify-between gap-4">
            <div className="space-y-1">
              <h1 className="text-3xl font-extrabold tracking-tight">
                Watch History
              </h1>
              <p className="text-sm text-neutral-400">
                {liveContinue.length > 0
                  ? `${liveContinue.length} recent shows synced from your Crunchyroll history.`
                  : localContinue.length > 0
                    ? `${localContinue.length} recently launched episodes in Rustyroll.`
                    : "Episodes you watch will appear here."}
              </p>
            </div>
            <button
              onClick={() => setActiveTab("home")}
              className="cursor-pointer rounded-full border border-white/15 bg-white/5 px-4 py-1.5 text-xs font-medium text-neutral-200 hover:bg-white/15 hover:text-white transition"
            >
              ← Back to Home
            </button>
          </div>

          {allHistoryItems.length === 0 ? (
            <div className="rounded-xl border border-dashed border-white/15 bg-white/[0.02] p-10 text-center text-sm text-neutral-400">
              No watch history yet. Play an episode or click Sync Feed on Home.
            </div>
          ) : (
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
              {allHistoryItems.map((series) => {
                const progress = series.episodes[0]?.progressPercent ?? 0;
                return (
                  <div
                    key={series.id}
                    onClick={() => setSelectedSeries(series)}
                    className="group relative flex flex-col overflow-hidden rounded-lg bg-[#1f1f1f] cursor-pointer transition-transform duration-200 hover:scale-[1.03] hover:z-10 shadow-md hover:shadow-2xl"
                  >
                    <div
                      className="relative flex h-40 w-full flex-col justify-between p-4 overflow-hidden"
                      style={{ background: series.cardGradient }}
                    >
                      {(series.backdropUrl || series.posterUrl) && (
                        <>
                          <img
                            src={series.backdropUrl || series.posterUrl}
                            alt={series.title}
                            loading="lazy"
                            className="pointer-events-none absolute inset-0 h-full w-full object-cover transition-transform duration-300 group-hover:scale-105"
                          />
                          <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/85 via-black/25 to-black/30" />
                        </>
                      )}
                      <div className="relative z-10 flex items-center justify-between">
                        <span className="rounded bg-black/55 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-neutral-100 backdrop-blur-sm">
                          {progress >= 100
                            ? "Watched"
                            : progress > 0
                              ? `${Math.round(progress)}%`
                              : "Recent"}
                        </span>
                      </div>
                      <div className="relative z-10 space-y-1">
                        <h3 className="text-base font-extrabold leading-tight text-white drop-shadow line-clamp-1">
                          {series.title}
                        </h3>
                        <p className="text-xs text-neutral-200/85 line-clamp-1">
                          {series.tagline}
                        </p>
                      </div>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          handlePlay(series, series.episodes[0]);
                        }}
                        title={`Play ${series.title}`}
                        className="cursor-pointer absolute right-3 bottom-3 z-20 flex h-9 w-9 items-center justify-center rounded-full bg-white text-black opacity-0 shadow-lg transition-all duration-200 group-hover:opacity-100 hover:scale-110"
                      >
                        <Play className="h-4 w-4 fill-black ml-0.5" />
                      </button>
                    </div>
                    {progress > 0 && (
                      <div className="h-1 w-full bg-white/15">
                        <div
                          className={`h-full transition-all ${
                            progress >= 100
                              ? "bg-emerald-400/80"
                              : "bg-[var(--rr-accent)]"
                          }`}
                          style={{
                            width: `${Math.min(Math.max(progress, 2), 100)}%`,
                          }}
                        />
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </main>
      )}

      {activeTab === "settings" && (
        <SettingsView
          snapshot={snapshot}
          lastLoginNavUrl={lastLoginNavUrl}
          onOpenLogin={() => runAction(() => api.openLoginWebview())}
          onCloseLogin={() => runAction(() => api.closeLoginWebview())}
          onConfirmSignedIn={() =>
            runAction(() =>
              api.confirmSignedIn(lastLoginNavUrl ?? undefined, "Crunchyroll")
            )
          }
          onSignOut={() => runAction(() => api.signOut())}
          onLaunchUrl={(url, title) =>
            runAction(() => api.openPlayerWebview(url, title))
          }
          onClosePlayer={() => runAction(() => api.closePlayerWebview())}
          onToggleCleanChrome={handleToggleCleanChrome}
          onSaveAccountLabel={(label) =>
            runAction(() => api.setAccountLabel(label))
          }
        />
      )}

      {selectedSeries && (
        <SeriesModal
          series={selectedSeries}
          inWatchlist={watchlistIds.has(selectedSeries.id)}
          onClose={() => setSelectedSeries(null)}
          onPlayEpisode={(s, ep) => {
            handlePlay(s, ep);
            setSelectedSeries(null);
          }}
          onToggleWatchlist={handleToggleWatchlist}
        />
      )}
    </div>
  );
}
