import { Search, Settings, User, X } from "lucide-react";
import { useEffect, useState } from "react";
import type { PlayerStatus, SessionInfo } from "../types";

export type NavTab = "home" | "mylist" | "history" | "settings";

interface TopNavProps {
  activeTab: NavTab;
  onTabChange: (tab: NavTab) => void;
  searchQuery: string;
  onSearchChange: (q: string) => void;
  session: SessionInfo;
  player: PlayerStatus;
  onOpenLogin: () => void;
  onClosePlayer: () => void;
  onConfirmLogin: () => void;
}

export function TopNav({
  activeTab,
  onTabChange,
  searchQuery,
  onSearchChange,
  session,
  player,
  onOpenLogin,
  onClosePlayer,
  onConfirmLogin,
}: TopNavProps) {
  const [scrolled, setScrolled] = useState(false);
  const [searchOpen, setSearchOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 24);
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  return (
    <header
      className={`drag-region fixed top-0 left-0 right-0 z-40 flex h-16 items-center justify-between px-8 pl-20 transition-colors duration-300 ${
        player.player_webview_open
          ? "bg-[#0d0d0f] border-b border-white/10"
          : scrolled
            ? "bg-[#141414]/95 backdrop-blur-md border-b border-white/5"
            : "bg-gradient-to-b from-black/85 via-black/45 to-transparent"
      }`}
    >
      {/* Left: Logo + Nav */}
      <div className="no-drag flex items-center gap-8">
        <button
          onClick={() => onTabChange("home")}
          className="cursor-pointer flex items-center"
          title="Rustyroll Home"
        >
          <img
            src="/rustyroll-logo.png"
            alt="Rustyroll"
            className="h-7 w-auto object-contain select-none"
          />
        </button>

        <nav className="flex items-center gap-5 text-sm font-medium">
          {(
            [
              { id: "home", label: "Home" },
              { id: "mylist", label: "My List" },
              { id: "history", label: "History" },
              { id: "settings", label: "Settings" },
            ] as const
          ).map((item) => (
            <button
              key={item.id}
              onClick={() => onTabChange(item.id)}
              className={`cursor-pointer transition-colors ${
                activeTab === item.id
                  ? "text-white font-semibold"
                  : "text-neutral-300 hover:text-white"
              }`}
            >
              {item.label}
            </button>
          ))}
        </nav>
      </div>

      {/* Right: Search + Lazy WKWebView Pill + Account */}
      <div className="no-drag flex items-center gap-3">
        {searchOpen ? (
          <div className="flex items-center gap-2 rounded-full border border-white/20 bg-black/75 px-3 py-1.5 backdrop-blur">
            <Search className="h-4 w-4 text-neutral-300" />
            <input
              autoFocus
              value={searchQuery}
              onChange={(e) => {
                onSearchChange(e.target.value);
                if (activeTab !== "home") onTabChange("home");
              }}
              placeholder="Search anime..."
              className="w-44 bg-transparent text-sm text-white placeholder-neutral-400 outline-none"
            />
            <button
              onClick={() => {
                onSearchChange("");
                setSearchOpen(false);
              }}
              className="cursor-pointer text-neutral-400 hover:text-white"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        ) : (
          <button
            onClick={() => setSearchOpen(true)}
            title="Search"
            className="cursor-pointer rounded-full p-2 text-neutral-200 hover:bg-white/10 hover:text-white transition"
          >
            <Search className="h-4 w-4" />
          </button>
        )}

        {/* Lazy WKWebView Live Status Pill */}
        {player.player_webview_open ? (
          <button
            onClick={onClosePlayer}
            className="cursor-pointer flex items-center gap-2 rounded-full bg-white/10 border border-white/20 px-4 py-1.5 text-xs font-semibold text-white hover:bg-white/20 transition"
            title="Close player WKWebView and return to browsing"
          >
            <span>← Back</span>
            {player.active_title && (
              <span className="max-w-44 truncate text-neutral-300 font-normal">
                · {player.active_title}
              </span>
            )}
          </button>
        ) : player.login_webview_open ? (
          <button
            onClick={onConfirmLogin}
            className="cursor-pointer flex items-center gap-2 rounded-full bg-amber-500/20 border border-amber-400/40 px-3 py-1 text-xs font-medium text-amber-200 hover:bg-amber-500/30 transition"
            title="Click if you finished signing in to close the popup"
          >
            <span className="h-2 w-2 rounded-full bg-amber-400 animate-pulse" />
            Finish Sign In · Close
          </button>
        ) : (
          <span
            className="hidden sm:flex items-center gap-1.5 rounded-full bg-white/5 border border-white/10 px-3 py-1 text-xs text-neutral-300"
            title="Playback WKWebView is destroyed — 0 MB extra RAM while browsing"
          >
            <span className="h-1.5 w-1.5 rounded-full bg-neutral-400" />
            WKWebView Idle
          </span>
        )}

        {session.signed_in ? (
          <button
            onClick={() => onTabChange("settings")}
            className="cursor-pointer flex items-center gap-2 rounded-full bg-white/10 hover:bg-white/20 px-3 py-1.5 text-xs font-medium transition"
          >
            <User className="h-3.5 w-3.5 text-[var(--rr-accent)]" />
            <span>{session.account_label ?? "Signed In"}</span>
          </button>
        ) : (
          <button
            onClick={onOpenLogin}
            className="cursor-pointer rounded-full bg-[var(--rr-accent)] hover:bg-[var(--rr-accent-hover)] px-4 py-1.5 text-xs font-semibold text-black transition"
          >
            Sign In
          </button>
        )}

        <button
          onClick={() => onTabChange("settings")}
          title="Settings"
          className="cursor-pointer rounded-full p-2 text-neutral-300 hover:bg-white/10 hover:text-white transition"
        >
          <Settings className="h-4 w-4" />
        </button>
      </div>
    </header>
  );
}
