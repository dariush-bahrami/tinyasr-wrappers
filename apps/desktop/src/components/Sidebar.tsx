import { AudioLines, Box, Settings } from "lucide-react";
import type { LanguageInfo, NavTab } from "../lib/types";

interface SidebarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  activePackId: string | null;
  activeLanguage: LanguageInfo | null;
  installedCount: number;
  isJobActive?: boolean;
}

const NAV_ITEMS: { id: NavTab; label: string; icon: typeof AudioLines }[] = [
  { id: "transcribe", label: "Transcribe", icon: AudioLines },
  { id: "models", label: "Models", icon: Box },
  { id: "settings", label: "Settings", icon: Settings },
];

export function Sidebar({
  activeTab,
  onSelectTab,
  activePackId,
  activeLanguage,
  installedCount,
  isJobActive = false,
}: SidebarProps) {
  return (
    <>
      <aside className="hidden w-56 shrink-0 flex-col border-r border-border bg-sidebar p-3 select-none md:flex">
        <div className="mb-5 flex items-center gap-2.5 px-2 pt-1">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-ink text-panel shadow-sm">
            <AudioLines className="h-4 w-4" aria-hidden="true" />
          </div>
          <div className="min-w-0">
            <div className="truncate text-sm font-semibold tracking-tight text-ink">TinyASR</div>
            <div className="truncate text-[11px] text-ink-subtle">On-device speech to text</div>
          </div>
        </div>

        <nav className="flex flex-1 flex-col gap-1" aria-label="Main navigation">
          {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
            const isActive = activeTab === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => onSelectTab(id)}
                aria-current={isActive ? "page" : undefined}
                className={`flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-sm font-medium transition-colors ${
                  isActive
                    ? "bg-panel text-ink shadow-xs ring-1 ring-border"
                    : "text-ink-muted hover:bg-panel/60 hover:text-ink"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  <Icon className="h-4 w-4 shrink-0" aria-hidden="true" />
                  {label}
                </span>
                {id === "transcribe" && isJobActive ? (
                  <span
                    className="h-2 w-2 shrink-0 animate-pulse rounded-full bg-danger"
                    aria-label="Transcription active"
                    title="Transcription or recording in progress"
                  />
                ) : null}
                {id === "models" && installedCount > 0 ? (
                  <span className="rounded-full bg-accent-soft px-1.5 py-0.5 text-[11px] font-semibold text-accent">
                    {installedCount}
                  </span>
                ) : null}
              </button>
            );
          })}
        </nav>

        <button
          type="button"
          onClick={() => onSelectTab("models")}
          className="mt-3 rounded-lg border border-border bg-panel p-2.5 text-left transition-colors hover:border-accent/40"
        >
          <div className="text-[11px] font-medium uppercase tracking-wide text-ink-subtle">
            Active Model
          </div>
          {activePackId && activeLanguage ? (
            <div className="mt-1 space-y-0.5">
              <div className="truncate text-xs font-semibold text-ink">{activePackId}</div>
              <div className="flex items-center gap-1.5 text-xs text-ink-muted" dir="auto">
                <span>{activeLanguage.native_name}</span>
                <span className="rounded bg-sidebar px-1 py-0.5 font-mono text-[10px] text-ink-subtle">
                  {activeLanguage.code}
                </span>
              </div>
            </div>
          ) : (
            <div className="mt-1 text-xs text-ink-subtle">None selected</div>
          )}
        </button>
      </aside>

      <nav
        aria-label="Mobile navigation"
        className="flex shrink-0 items-stretch border-t border-border bg-sidebar pb-[env(safe-area-inset-bottom)] select-none md:hidden"
      >
        {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
          const isActive = activeTab === id;
          return (
            <button
              key={id}
              type="button"
              onClick={() => onSelectTab(id)}
              aria-current={isActive ? "page" : undefined}
              className={`relative flex flex-1 flex-col items-center justify-center gap-1 py-2.5 text-[11px] font-medium transition-colors ${
                isActive ? "text-accent" : "text-ink-muted hover:text-ink"
              }`}
            >
              <span className="relative inline-flex items-center justify-center">
                <Icon className="h-5 w-5" aria-hidden="true" />
                {id === "transcribe" && isJobActive ? (
                  <span
                    className="absolute -right-1 -top-1 h-2 w-2 animate-pulse rounded-full bg-danger"
                    aria-label="Transcription active"
                    title="Transcription or recording in progress"
                  />
                ) : null}
                {id === "models" && installedCount > 0 ? (
                  <span className="absolute -right-3 -top-1.5 rounded-full bg-accent-soft px-1 text-[10px] font-semibold leading-4 text-accent">
                    {installedCount}
                  </span>
                ) : null}
              </span>
              <span>{label}</span>
            </button>
          );
        })}
      </nav>
    </>
  );
}
