import { AlertCircle, ExternalLink, FolderOpen, RotateCcw, X } from "lucide-react";
import { formatBytes } from "../lib/format";
import type { AppStateSnapshot } from "../lib/types";

interface SettingsViewProps {
  appState: AppStateSnapshot;
  isJobActive?: boolean;
  onPickModelsDir: () => void;
  onOpenModelsDir: () => void;
  onResetModelsDir: () => void;
  onChangeThreads: (threads: number) => void;
  onDismissError: () => void;
  saving: boolean;
  error: string | null;
}

export function SettingsView({
  appState,
  isJobActive = false,
  onPickModelsDir,
  onOpenModelsDir,
  onResetModelsDir,
  onChangeThreads,
  onDismissError,
  saving,
  error,
}: SettingsViewProps) {
  const { settings, default_models_dir, default_threads, total_disk_bytes, platform } = appState;
  const isAndroid = platform === "android";
  const isDefaultDir = settings.models_dir === default_models_dir;
  const disabled = saving || isJobActive;

  return (
    <div className="flex h-full flex-col gap-5 overflow-y-auto p-4 md:gap-6 md:p-6">
      <header>
        <h1 className="text-xl font-semibold tracking-tight text-ink">Settings</h1>
        <p className="mt-1 text-sm text-ink-muted">
          Configure local model storage and CPU inference defaults.
        </p>
      </header>

      {isJobActive ? (
        <div className="flex items-center gap-2 rounded-lg border border-accent/30 bg-accent-soft/40 px-3.5 py-2.5 text-xs text-ink">
          <AlertCircle className="h-3.5 w-3.5 shrink-0 text-accent" aria-hidden="true" />
          <span>
            Stop the active transcription or recording to change storage or thread settings.
          </span>
        </div>
      ) : null}

      {error ? (
        <div className="flex items-start justify-between gap-2 rounded-lg border border-danger/30 bg-danger-soft/50 px-3.5 py-2.5 text-xs text-danger">
          <span className="flex items-start gap-2">
            <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            <span>{error}</span>
          </span>
          <button
            type="button"
            onClick={onDismissError}
            aria-label="Dismiss error"
            className="shrink-0 opacity-75 hover:opacity-100"
          >
            <X className="h-3.5 w-3.5" aria-hidden="true" />
          </button>
        </div>
      ) : null}

      <section className="rounded-xl border border-border bg-panel p-5">
        <div className="flex items-start justify-between gap-4">
          <div>
            <h2 className="text-sm font-semibold text-ink">Model Storage</h2>
            <p className="mt-0.5 text-xs text-ink-subtle">
              Uncompressed .tzf models and Silero VAD are cached locally and never uploaded.
            </p>
          </div>
          <span className="shrink-0 rounded-full bg-sidebar px-2.5 py-1 font-mono text-xs text-ink-muted">
            {formatBytes(total_disk_bytes)} used
          </span>
        </div>

        <div className="mt-4 rounded-lg border border-border bg-surface px-3 py-2 font-mono text-xs text-ink break-all">
          {settings.models_dir}
        </div>

        {!isAndroid ? (
          <div className="mt-3 flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={disabled}
              onClick={onPickModelsDir}
              className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink transition-colors hover:border-accent/50 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <FolderOpen className="h-3.5 w-3.5" aria-hidden="true" />
              Choose Folder
            </button>
            <button
              type="button"
              onClick={onOpenModelsDir}
              className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink transition-colors hover:border-accent/50"
            >
              <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
              Open Folder
            </button>
            {!isDefaultDir ? (
              <button
                type="button"
                disabled={disabled}
                onClick={onResetModelsDir}
                className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink-muted transition-colors hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
              >
                <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
                Reset to Default
              </button>
            ) : null}
          </div>
        ) : (
          <p className="mt-2.5 text-[11px] text-ink-subtle">
            Stored in private app storage on your device. Uninstall removes downloaded packs.
          </p>
        )}
      </section>

      <section className="rounded-xl border border-border bg-panel p-5">
        <h2 className="text-sm font-semibold text-ink">CPU Threads</h2>
        <p className="mt-0.5 text-xs text-ink-subtle">
          Recommended default on this device is <span className="font-mono">{default_threads}</span>{" "}
          (capped at 4 to avoid extra thread overhead on short clips).
        </p>

        <div className="mt-4 flex items-center gap-4">
          <label className="flex items-center gap-3 text-xs font-medium text-ink">
            <span>Threads</span>
            <input
              type="range"
              min={1}
              max={16}
              value={Math.min(16, settings.threads)}
              disabled={disabled}
              onChange={(e) => onChangeThreads(Number(e.target.value))}
              aria-label="CPU threads"
              className="w-40 accent-accent disabled:cursor-not-allowed disabled:opacity-50"
            />
          </label>
          <span className="w-8 rounded-md border border-border bg-surface py-1 text-center font-mono text-xs font-semibold text-ink">
            {settings.threads}
          </span>
        </div>
      </section>

      <section className="rounded-xl border border-border bg-panel p-5">
        <h2 className="text-sm font-semibold text-ink">Pinned Upstream Versions</h2>
        <dl className="mt-3 grid grid-cols-1 gap-2.5 text-xs sm:grid-cols-[140px_1fr]">
          <dt className="text-ink-subtle">Runtime API</dt>
          <dd className="font-mono text-ink">v{appState.api_version}</dd>
          <dt className="text-ink-subtle">tinyasr commit</dt>
          <dd className="font-mono text-ink break-all">{appState.runtime_commit}</dd>
          <dt className="text-ink-subtle">Model repository</dt>
          <dd className="font-mono text-ink">{appState.hf_repo}</dd>
          <dt className="text-ink-subtle">Model revision</dt>
          <dd className="font-mono text-ink break-all">{appState.hf_revision}</dd>
        </dl>
      </section>
    </div>
  );
}
