import { Check, Info, Play, Plus } from "lucide-react";
import type { Series } from "../types";

interface HeroBannerProps {
  series: Series;
  inWatchlist: boolean;
  onPlay: (series: Series) => void;
  onMoreInfo: (series: Series) => void;
  onToggleWatchlist: (series: Series) => void;
}

export function HeroBanner({
  series,
  inWatchlist,
  onPlay,
  onMoreInfo,
  onToggleWatchlist,
}: HeroBannerProps) {
  return (
    <section
      className="relative flex min-h-[72vh] w-full items-end overflow-hidden px-12 pb-20 pt-28"
      style={{ background: series.backdropGradient }}
    >
      {series.backdropUrl && (
        <img
          src={series.backdropUrl}
          alt={series.title}
          className="pointer-events-none absolute inset-0 h-full w-full object-cover object-center opacity-75"
        />
      )}
      {/* Subtle atmospheric glow */}
      <div
        className="pointer-events-none absolute -right-20 top-10 h-96 w-96 rounded-full opacity-30 blur-[110px]"
        style={{ backgroundColor: series.accentColor }}
      />
      {/* Netflix bottom & left vignette */}
      <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-[#141414] via-[#141414]/25 to-transparent" />
      <div className="pointer-events-none absolute inset-0 bg-gradient-to-r from-[#141414]/90 via-[#141414]/40 to-transparent" />

      <div className="relative z-10 max-w-2xl space-y-5">
        <div className="flex flex-wrap items-center gap-2.5 text-xs font-semibold tracking-wider uppercase">
          <span
            className="rounded px-2 py-0.5 text-black"
            style={{ backgroundColor: series.accentColor }}
          >
            Featured
          </span>
          <span className="text-neutral-200">{series.year}</span>
          <span className="rounded border border-white/25 px-1.5 py-0.5 text-[10px] text-neutral-200">
            {series.rating}
          </span>
          <span className="text-neutral-300">
            {series.episodeCount} Episodes
          </span>
        </div>

        <h1 className="text-5xl font-black leading-[1.05] tracking-tight text-white drop-shadow-lg sm:text-6xl">
          {series.title}
        </h1>

        <p className="text-base leading-relaxed text-neutral-200/90 line-clamp-3">
          {series.synopsis}
        </p>

        <div className="flex flex-wrap items-center gap-3 pt-1">
          <button
            onClick={() => onPlay(series)}
            className="cursor-pointer flex items-center gap-2 rounded-md bg-white px-7 py-2.5 text-sm font-bold text-black hover:bg-neutral-200 transition shadow-lg"
          >
            <Play className="h-4 w-4 fill-black" />
            Play
          </button>

          <button
            onClick={() => onMoreInfo(series)}
            className="cursor-pointer flex items-center gap-2 rounded-md bg-neutral-500/45 px-6 py-2.5 text-sm font-semibold text-white backdrop-blur-sm hover:bg-neutral-500/65 transition"
          >
            <Info className="h-4 w-4" />
            More Info
          </button>

          <button
            onClick={() => onToggleWatchlist(series)}
            className="cursor-pointer flex items-center gap-2 rounded-md border border-white/25 bg-black/35 px-4 py-2.5 text-sm font-medium text-white backdrop-blur-sm hover:bg-white/15 transition"
          >
            {inWatchlist ? (
              <>
                <Check className="h-4 w-4 text-[var(--rr-accent)]" />
                In My List
              </>
            ) : (
              <>
                <Plus className="h-4 w-4" />
                My List
              </>
            )}
          </button>
        </div>
      </div>
    </section>
  );
}
