import { Check, ChevronDown, Loader2, Play, Plus, X } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { api } from "../api";
import type { Episode, Series } from "../types";

interface SeriesModalProps {
  series: Series;
  inWatchlist: boolean;
  onClose: () => void;
  onPlayEpisode: (series: Series, episode?: Episode) => void;
  onToggleWatchlist: (series: Series) => void;
}

export function SeriesModal({
  series,
  inWatchlist,
  onClose,
  onPlayEpisode,
  onToggleWatchlist,
}: SeriesModalProps) {
  const [liveEpisodes, setLiveEpisodes] = useState<Episode[]>(series.episodes);
  const [loadingEpisodes, setLoadingEpisodes] = useState(false);
  const [selectedSeason, setSelectedSeason] = useState<number>(
    series.episodes[0]?.seasonNumber ?? 1
  );

  useEffect(() => {
    setLiveEpisodes(series.episodes);
    setSelectedSeason(series.episodes[0]?.seasonNumber ?? 1);
    if (!series.isLive) return;
    let cancelled = false;
    setLoadingEpisodes(true);
    api
      .fetchSeriesEpisodes(series.id)
      .then((eps) => {
        if (cancelled || eps.length === 0) return;
        const mapped: Episode[] = eps.map((e) => ({
          id: e.id,
          number: e.episode_number,
          seasonNumber: e.season_number > 0 ? e.season_number : 1,
          title: e.title,
          durationLabel: `${e.duration_minutes}m`,
          url: e.watch_url,
          thumbnailUrl: e.thumbnail_url ?? undefined,
        }));
        setLiveEpisodes(mapped);
        const firstSeason = Math.min(
          ...mapped.map((m) => m.seasonNumber ?? 1)
        );
        setSelectedSeason(firstSeason);
      })
      .catch(() => {})
      .finally(() => {
        if (!cancelled) setLoadingEpisodes(false);
      });

    return () => {
      cancelled = true;
    };
  }, [series]);

  const availableSeasons = useMemo(() => {
    const set = new Set<number>();
    for (const ep of liveEpisodes) {
      set.add(ep.seasonNumber ?? 1);
    }
    return Array.from(set).sort((a, b) => a - b);
  }, [liveEpisodes]);

  const visibleEpisodes = useMemo(() => {
    if (availableSeasons.length <= 1) return liveEpisodes;
    return liveEpisodes.filter(
      (ep) => (ep.seasonNumber ?? 1) === selectedSeason
    );
  }, [liveEpisodes, availableSeasons, selectedSeason]);

  const totalCount = liveEpisodes.length || series.episodeCount;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-6 backdrop-blur-sm"
      onClick={onClose}
    >
      <div
        className="relative max-h-[88vh] w-full max-w-3xl overflow-y-auto rounded-xl bg-[#181818] shadow-2xl border border-white/10"
        onClick={(e) => e.stopPropagation()}
      >
        <button
          onClick={onClose}
          className="cursor-pointer absolute right-4 top-4 z-20 flex h-9 w-9 items-center justify-center rounded-full bg-black/65 text-white hover:bg-black transition"
        >
          <X className="h-4 w-4" />
        </button>

        {/* Modal Hero */}
        <div
          className="relative flex h-64 items-end overflow-hidden p-8"
          style={{ background: series.backdropGradient }}
        >
          {(series.backdropUrl || series.posterUrl) && (
            <img
              src={series.backdropUrl || series.posterUrl}
              alt={series.title}
              className="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-70"
            />
          )}
          <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-[#181818] via-[#181818]/25 to-transparent" />
          <div className="relative z-10 space-y-3">
            <h2 className="text-3xl font-black text-white drop-shadow">
              {series.title}
            </h2>
            <div className="flex items-center gap-3">
              <button
                onClick={() =>
                  onPlayEpisode(series, visibleEpisodes[0] ?? liveEpisodes[0])
                }
                className="cursor-pointer flex items-center gap-2 rounded-md bg-white px-6 py-2 text-sm font-bold text-black hover:bg-neutral-200 transition"
              >
                <Play className="h-4 w-4 fill-black" />
                Play
              </button>
              <button
                onClick={() => onToggleWatchlist(series)}
                className="cursor-pointer flex items-center gap-2 rounded-md border border-white/25 bg-black/40 px-4 py-2 text-sm font-medium text-white hover:bg-white/15 transition"
              >
                {inWatchlist ? (
                  <>
                    <Check className="h-4 w-4 text-[var(--rr-accent)]" />
                    In My List
                  </>
                ) : (
                  <>
                    <Plus className="h-4 w-4" />
                    Add to List
                  </>
                )}
              </button>
            </div>
          </div>
        </div>

        {/* Details */}
        <div className="space-y-6 p-8 pt-4">
          <div className="flex flex-wrap items-center gap-3 text-xs text-neutral-300">
            {series.year > 0 && (
              <span className="font-semibold text-white">{series.year}</span>
            )}
            <span className="rounded border border-white/25 px-1.5 py-0.5 text-[10px]">
              {series.rating}
            </span>
            {availableSeasons.length > 1 && (
              <span>{availableSeasons.length} Seasons</span>
            )}
            <span>
              {totalCount} {totalCount === 1 ? "Episode" : "Episodes"}
            </span>
            {series.genres.length > 0 && (
              <>
                <span className="text-neutral-500">•</span>
                <span>{series.genres.join(", ")}</span>
              </>
            )}
          </div>

          <p className="text-sm leading-relaxed text-neutral-200">
            {series.synopsis}
          </p>

          {/* Episodes + Season Selector */}
          <div className="space-y-3 pt-2">
            <div className="flex items-center justify-between gap-4">
              <div className="flex items-center gap-2">
                <h3 className="text-base font-bold text-white">Episodes</h3>
                {loadingEpisodes && (
                  <Loader2 className="h-3.5 w-3.5 animate-spin text-neutral-400" />
                )}
              </div>

              {availableSeasons.length > 1 && (
                <div className="relative">
                  <select
                    value={selectedSeason}
                    onChange={(e) => setSelectedSeason(Number(e.target.value))}
                    aria-label="Select season"
                    className="cursor-pointer appearance-none rounded-md border border-white/20 bg-[#242424] py-1.5 pl-3.5 pr-9 text-xs font-semibold text-white outline-none hover:border-white/40 focus:border-[var(--rr-accent)] transition"
                  >
                    {availableSeasons.map((seasonNum) => {
                      const count = liveEpisodes.filter(
                        (ep) => (ep.seasonNumber ?? 1) === seasonNum
                      ).length;
                      return (
                        <option key={seasonNum} value={seasonNum}>
                          Season {seasonNum} ({count}{" "}
                          {count === 1 ? "ep" : "eps"})
                        </option>
                      );
                    })}
                  </select>
                  <ChevronDown className="pointer-events-none absolute right-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-neutral-300" />
                </div>
              )}
            </div>

            <div className="divide-y divide-white/10 rounded-lg border border-white/10 bg-[#141414]">
              {visibleEpisodes.map((ep) => (
                <button
                  key={ep.id}
                  onClick={() => onPlayEpisode(series, ep)}
                  className="cursor-pointer flex w-full items-center gap-4 p-4 text-left hover:bg-white/5 transition"
                >
                  <span className="w-7 text-center text-lg font-bold text-neutral-400">
                    {ep.number}
                  </span>
                  {ep.thumbnailUrl && (
                    <img
                      src={ep.thumbnailUrl}
                      alt={ep.title}
                      loading="lazy"
                      className="h-14 w-24 flex-none rounded object-cover bg-neutral-900"
                    />
                  )}
                  <div className="flex-1 space-y-1">
                    <div className="flex items-center justify-between">
                      <span className="text-sm font-semibold text-white">
                        {ep.title}
                      </span>
                      <span className="text-xs text-neutral-400">
                        {ep.durationLabel}
                      </span>
                    </div>
                    {ep.progressPercent !== undefined && (
                      <div className="h-1 w-32 rounded bg-white/15 overflow-hidden">
                        <div
                          className="h-full bg-[var(--rr-accent)]"
                          style={{ width: `${ep.progressPercent}%` }}
                        />
                      </div>
                    )}
                  </div>
                  <div className="flex h-8 w-8 items-center justify-center rounded-full border border-white/20 text-white">
                    <Play className="h-3.5 w-3.5 fill-white ml-0.5" />
                  </div>
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
