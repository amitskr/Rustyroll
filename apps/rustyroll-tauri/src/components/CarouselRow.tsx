import { ChevronRight, Play } from "lucide-react";
import type { Series } from "../types";

interface CarouselRowProps {
  title: string;
  items: Series[];
  onPlay: (series: Series) => void;
  onSelect: (series: Series) => void;
  showProgress?: boolean;
  onViewMore?: () => void;
  viewMoreLabel?: string;
}

export function CarouselRow({
  title,
  items,
  onPlay,
  onSelect,
  showProgress = false,
  onViewMore,
  viewMoreLabel = "View More",
}: CarouselRowProps) {
  if (items.length === 0) return null;

  return (
    <section className="space-y-3 px-12">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-lg font-bold tracking-tight text-white">{title}</h2>
        {onViewMore && (
          <button
            onClick={onViewMore}
            className="cursor-pointer flex items-center gap-1 rounded-full border border-white/15 bg-white/5 px-3 py-1 text-xs font-medium text-neutral-200 hover:bg-white/15 hover:text-white transition"
          >
            {viewMoreLabel}
            <ChevronRight className="h-3.5 w-3.5" />
          </button>
        )}
      </div>
      <div className="no-scrollbar flex gap-4 overflow-x-auto pb-4 pt-1">
        {items.map((series) => {
          const progress = series.episodes[0]?.progressPercent ?? 0;

          return (
            <div
              key={series.id}
              onClick={() => onSelect(series)}
              className="group relative flex-none w-72 cursor-pointer overflow-hidden rounded-lg bg-[#1f1f1f] transition-transform duration-200 hover:scale-[1.04] hover:z-10 shadow-md hover:shadow-2xl"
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
                    {series.genres[0] || (series.isLive ? "Anime" : "Series")}
                  </span>
                  <span className="text-[11px] font-medium text-neutral-200/90">
                    {series.year || ""}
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

                {/* Hover Play button */}
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onPlay(series);
                  }}
                  title={`Play ${series.title}`}
                  className="cursor-pointer absolute right-3 bottom-3 z-20 flex h-9 w-9 items-center justify-center rounded-full bg-white text-black opacity-0 shadow-lg transition-all duration-200 group-hover:opacity-100 hover:scale-110"
                >
                  <Play className="h-4 w-4 fill-black ml-0.5" />
                </button>
              </div>

              {showProgress && progress > 0 && (
                <div className="h-1 w-full bg-white/15">
                  <div
                    className={`h-full transition-all ${
                      progress >= 100 ? "bg-emerald-400/80" : "bg-[var(--rr-accent)]"
                    }`}
                    style={{ width: `${Math.min(Math.max(progress, 2), 100)}%` }}
                  />
                </div>
              )}
            </div>
          );
        })}
        {onViewMore && (
          <button
            onClick={onViewMore}
            className="cursor-pointer flex-none flex h-40 w-44 flex-col items-center justify-center gap-2 rounded-lg border border-dashed border-white/20 bg-white/[0.03] text-neutral-200 hover:border-[var(--rr-accent)] hover:bg-white/[0.07] hover:text-white transition"
          >
            <div className="flex h-10 w-10 items-center justify-center rounded-full bg-white/10">
              <ChevronRight className="h-5 w-5" />
            </div>
            <span className="text-xs font-semibold">{viewMoreLabel}</span>
          </button>
        )}
      </div>
    </section>
  );
}
