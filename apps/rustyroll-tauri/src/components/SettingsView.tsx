import { CheckCircle2, LogOut, Play, Shield, Trash2 } from "lucide-react";
import { useState } from "react";
import type { AppSnapshot } from "../types";

interface SettingsViewProps {
  snapshot: AppSnapshot;
  lastLoginNavUrl: string | null;
  onOpenLogin: () => void;
  onCloseLogin: () => void;
  onConfirmSignedIn: () => void;
  onSignOut: () => void;
  onLaunchUrl: (url: string, title: string) => void;
  onClosePlayer: () => void;
  onToggleCleanChrome: (enabled: boolean) => void;
  onSaveAccountLabel: (label: string) => void;
}

export function SettingsView({
  snapshot,
  lastLoginNavUrl,
  onOpenLogin,
  onCloseLogin,
  onConfirmSignedIn,
  onSignOut,
  onLaunchUrl,
  onClosePlayer,
  onToggleCleanChrome,
  onSaveAccountLabel,
}: SettingsViewProps) {
  const [testUrl, setTestUrl] = useState(
    "https://www.crunchyroll.com/series/GDKHZEJ0K/solo-leveling"
  );
  const [labelDraft, setLabelDraft] = useState(
    snapshot.session.account_label ?? ""
  );

  return (
    <div className="mx-auto max-w-3xl space-y-6 px-12 pb-16 pt-24">
      <div className="space-y-1">
        <h1 className="text-3xl font-extrabold tracking-tight">Settings</h1>
        <p className="text-sm text-neutral-400">
          Manage your Crunchyroll session and Lazy WKWebView playback engine.
        </p>
      </div>

      {/* Account & Lazy Login WebView */}
      <section className="space-y-4 rounded-xl border border-white/10 bg-[#1c1c1c] p-6">
        <div className="flex items-start justify-between gap-4">
          <div className="space-y-1">
            <h2 className="text-base font-bold text-white flex items-center gap-2">
              <Shield className="h-4 w-4 text-[var(--rr-accent)]" />
              Crunchyroll Session (Lazy Login WKWebView)
            </h2>
            <p className="text-xs text-neutral-400 leading-relaxed">
              Sign in through Crunchyroll&apos;s real login page inside a temporary
              macOS WKWebView. Rustyroll never sees your password, and destroys the
              login WebView immediately once you&apos;re done.
            </p>
          </div>
          {snapshot.session.signed_in && (
            <span className="flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-3 py-1 text-xs font-medium text-emerald-300">
              <CheckCircle2 className="h-3.5 w-3.5" />
              Active
            </span>
          )}
        </div>

        {snapshot.player.login_webview_open && (
          <div className="rounded-lg border border-amber-400/30 bg-amber-500/10 p-4 text-xs text-amber-100 space-y-2">
            <p className="font-semibold">
              Login WKWebView is currently open.
            </p>
            {lastLoginNavUrl && (
              <p className="truncate text-amber-200/80">
                Current URL: {lastLoginNavUrl}
              </p>
            )}
            <div className="flex items-center gap-2 pt-1">
              <button
                onClick={onConfirmSignedIn}
                className="cursor-pointer rounded-md bg-[var(--rr-accent)] px-3.5 py-1.5 text-xs font-bold text-black hover:bg-[var(--rr-accent-hover)] transition"
              >
                I&apos;m Signed In (Close Login WebView)
              </button>
              <button
                onClick={onCloseLogin}
                className="cursor-pointer rounded-md border border-white/20 px-3.5 py-1.5 text-xs font-medium text-white hover:bg-white/10 transition"
              >
                Cancel &amp; Destroy
              </button>
            </div>
          </div>
        )}

        {snapshot.session.signed_in && (
          <div className="flex flex-wrap items-center gap-2 pt-1">
            <input
              value={labelDraft}
              onChange={(e) => setLabelDraft(e.target.value)}
              placeholder="Display name (e.g. Amit)"
              className="w-56 rounded-md border border-white/15 bg-black/40 px-3 py-1.5 text-xs text-white outline-none focus:border-[var(--rr-accent)]"
            />
            <button
              onClick={() => onSaveAccountLabel(labelDraft)}
              disabled={!labelDraft.trim()}
              className="cursor-pointer rounded-md border border-white/15 bg-white/10 px-3.5 py-1.5 text-xs font-medium text-white hover:bg-white/20 transition disabled:opacity-40"
            >
              Update Display Name
            </button>
          </div>
        )}

        <div className="flex flex-wrap items-center gap-3">
          <button
            onClick={onOpenLogin}
            className="cursor-pointer rounded-md bg-white px-4 py-2 text-xs font-bold text-black hover:bg-neutral-200 transition"
          >
            {snapshot.session.signed_in ? "Re-open Login WebView" : "Sign In with WKWebView"}
          </button>

          {snapshot.session.signed_in && (
            <button
              onClick={onSignOut}
              className="cursor-pointer flex items-center gap-1.5 rounded-md border border-white/15 px-4 py-2 text-xs font-medium text-neutral-200 hover:bg-white/10 transition"
            >
              <LogOut className="h-3.5 w-3.5" />
              Reset Session Status
            </button>
          )}
        </div>
      </section>

      {/* Direct FairPlay Playback PoC Tester */}
      <section className="space-y-4 rounded-xl border border-white/10 bg-[#1c1c1c] p-6">
        <div className="space-y-1">
          <h2 className="text-base font-bold text-white">
            Player Backend &amp; Quick Test
          </h2>
          <p className="text-xs text-neutral-400">
            Active backend:{" "}
            <span className="font-semibold text-neutral-200">
              Lazy WKWebView (macOS FairPlay)
            </span>{" "}
            — Windows WebView2 and out-of-process CEF Helper fallback are stubbed in{" "}
            <code className="text-neutral-300">rustyroll-core</code>.
          </p>
        </div>

        <label className="flex cursor-pointer items-center justify-between rounded-lg border border-white/10 bg-black/25 px-4 py-3 text-sm">
          <div>
            <div className="font-medium text-white">Hide Crunchyroll page chrome</div>
            <div className="text-xs text-neutral-400">
              Injects minimal CSS in the playback WKWebView to hide headers &amp; footers.
            </div>
          </div>
          <input
            type="checkbox"
            checked={snapshot.config.hide_web_chrome_on_playback}
            onChange={(e) => onToggleCleanChrome(e.target.checked)}
            className="h-4 w-4 accent-[var(--rr-accent)]"
          />
        </label>

        <div className="space-y-2">
          <label className="text-xs font-medium text-neutral-300">
            Test any Crunchyroll episode or series URL
          </label>
          <div className="flex gap-2">
            <input
              value={testUrl}
              onChange={(e) => setTestUrl(e.target.value)}
              placeholder="https://www.crunchyroll.com/watch/..."
              className="flex-1 rounded-md border border-white/15 bg-black/40 px-3 py-2 text-xs text-white outline-none focus:border-[var(--rr-accent)]"
            />
            <button
              onClick={() => onLaunchUrl(testUrl, "Crunchyroll Test")}
              className="cursor-pointer flex items-center gap-1.5 rounded-md bg-[var(--rr-accent)] px-4 py-2 text-xs font-bold text-black hover:bg-[var(--rr-accent-hover)] transition"
            >
              <Play className="h-3.5 w-3.5 fill-black" />
              Open Player
            </button>
            {snapshot.player.player_webview_open && (
              <button
                onClick={onClosePlayer}
                className="cursor-pointer flex items-center gap-1.5 rounded-md border border-red-400/35 bg-red-500/15 px-3 py-2 text-xs font-medium text-red-200 hover:bg-red-500/25 transition"
              >
                <Trash2 className="h-3.5 w-3.5" />
                Destroy
              </button>
            )}
          </div>
        </div>
      </section>

      {/* Architecture Preview: UI Mode */}
      <section className="space-y-3 rounded-xl border border-white/10 bg-[#1c1c1c] p-6">
        <h2 className="text-base font-bold text-white">Player Backends &amp; Shortcuts</h2>
        <div className="grid grid-cols-1 gap-2 text-xs sm:grid-cols-3">
          <div className="rounded-lg border border-emerald-400/30 bg-emerald-500/10 p-3">
            <div className="font-semibold text-emerald-200">macOS</div>
            <div className="text-neutral-300 mt-0.5">Lazy WKWebView (Active)</div>
          </div>
          <div className="rounded-lg border border-white/10 bg-black/25 p-3">
            <div className="font-semibold text-neutral-200">Windows</div>
            <div className="text-neutral-400 mt-0.5">Lazy WebView2 (Planned)</div>
          </div>
          <div className="rounded-lg border border-white/10 bg-black/25 p-3">
            <div className="font-semibold text-neutral-200">Linux / Fallback</div>
            <div className="text-neutral-400 mt-0.5">CEF Helper IPC (0 MB idle)</div>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-4 pt-1 text-xs text-neutral-400">
          <span>
            <kbd className="rounded border border-white/20 bg-black/40 px-1.5 py-0.5 text-[10px] text-neutral-200">
              Esc
            </kbd>{" "}
            Close modal / destroy active player
          </span>
        </div>
      </section>

      <section className="space-y-2 rounded-xl border border-white/10 bg-[#1c1c1c] p-6">
        <h2 className="text-base font-bold text-white">Interface Mode</h2>
        <p className="text-xs text-neutral-400">
          Currently running <span className="text-white font-semibold">Tauri v2 (Netflix-inspired)</span>.
          The pure-Rust <code className="text-neutral-300">rustyroll-core</code> crate is
          already isolated so a native <code className="text-neutral-300">iced / egui</code> UI
          and switcher can be added later.
        </p>
      </section>
    </div>
  );
}
