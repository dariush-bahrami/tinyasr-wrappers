import {
  AlertCircle,
  CheckCircle2,
  Download,
  RotateCw,
  Search,
  ShieldCheck,
  Trash2,
  X,
} from "lucide-react";
import { useMemo, useState } from "react";
import { filterModels, formatBytes, formatStageLabel, friendlyErrorMessage } from "../lib/format";
import type { DownloadProgress, ModelEntry, ModelFilter } from "../lib/types";

interface ModelsViewProps {
  models: ModelEntry[];
  progressMap: Record<string, DownloadProgress>;
  errorsMap: Record<string, string>;
  isJobActive?: boolean;
  onDownload: (packId: string) => void;
  onCancel: (packId: string) => void;
  onDelete: (packId: string) => void;
  onSelectLanguage: (packId: string, langCode: string) => void;
  onDismissError: (packId: string) => void;
}

const FILTER_TABS: { id: ModelFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "installed", label: "Installed" },
  { id: "en", label: "English" },
  { id: "fa", label: "Persian (فارسی)" },
];

export function ModelsView({
  models,
  progressMap,
  errorsMap,
  isJobActive = false,
  onDownload,
  onCancel,
  onDelete,
  onSelectLanguage,
  onDismissError,
}: ModelsViewProps) {
  const [filter, setFilter] = useState<ModelFilter>("all");
  const [query, setQuery] = useState("");
  const [pendingDeleteId, setPendingDeleteId] = useState<string | null>(null);

  const vadModel = useMemo(() => models.find((m) => m.kind === "vad") ?? null, [models]);
  const vadProgress = vadModel ? progressMap[vadModel.id] : undefined;
  const filtered = useMemo(() => filterModels(models, filter, query), [models, filter, query]);
  const totalAsr = useMemo(() => models.filter((m) => m.kind === "asr").length, [models]);
  const installedAsr = useMemo(
    () => models.filter((m) => m.kind === "asr" && m.status === "installed").length,
    [models],
  );

  return (
    <div className="flex h-full flex-col gap-3 p-4 md:gap-4 md:p-6">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-ink">Models</h1>
          <p className="mt-1 text-sm text-ink-muted">
            Download verified TinyASR packs on demand. Each recognition uses exactly one language
            code (API v10).
          </p>
        </div>
        {vadModel ? (
          <div className="inline-flex items-center gap-2 rounded-full border border-border bg-panel px-3 py-1.5 text-xs">
            <ShieldCheck
              className={`h-3.5 w-3.5 ${
                vadModel.status === "installed" ? "text-success" : "text-ink-subtle"
              }`}
              aria-hidden="true"
            />
            <span className="font-medium text-ink">Silero VAD</span>
            <span className="text-ink-subtle">
              {vadProgress &&
              (vadProgress.stage === "downloading" ||
                vadProgress.stage === "verifying" ||
                vadProgress.stage === "extracting")
                ? formatStageLabel(vadProgress.stage)
                : vadModel.status === "installed"
                  ? "Installed"
                  : `Auto-fetches (${formatBytes(vadModel.compressed_bytes)})`}
            </span>
          </div>
        ) : null}
      </header>

      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-1 rounded-lg border border-border bg-panel p-1">
          {FILTER_TABS.map((tab) => {
            const active = filter === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => setFilter(tab.id)}
                className={`rounded-md px-2.5 py-1 text-xs font-medium transition-colors ${
                  active
                    ? "bg-accent text-white shadow-xs"
                    : "text-ink-muted hover:bg-sidebar hover:text-ink"
                }`}
                dir="auto"
              >
                {tab.label}
              </button>
            );
          })}
        </div>

        <label className="relative flex w-full min-w-0 flex-1 items-center sm:w-auto sm:min-w-[220px] sm:max-w-xs">
          <Search
            className="pointer-events-none absolute left-2.5 h-3.5 w-3.5 text-ink-subtle"
            aria-hidden="true"
          />
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search language, code, or pack..."
            aria-label="Search models"
            dir="auto"
            className="w-full rounded-lg border border-border bg-panel py-1.5 pl-8 pr-3 text-xs text-ink placeholder:text-ink-subtle focus:border-accent focus:outline-none"
          />
        </label>
      </div>

      <div className="text-xs text-ink-subtle">
        Showing {filtered.length} of {totalAsr} language packs · {installedAsr} installed
      </div>

      <div className="flex-1 overflow-y-auto pr-1">
        {filtered.length === 0 ? (
          <div className="flex flex-col items-center justify-center rounded-xl border border-dashed border-border bg-panel/60 p-10 text-center">
            <p className="text-sm font-medium text-ink">No matching model packs</p>
            <p className="mt-1 text-xs text-ink-subtle">
              {filter === "installed"
                ? "Install a pack from All to get started."
                : "Try searching by language name (e.g., Persian, English) or code (e.g., fa, en)."}
            </p>
          </div>
        ) : (
          <ul className="space-y-2.5 pb-4">
            {filtered.map((model) => {
              const progress = progressMap[model.id];
              const isBusy =
                model.status === "downloading" ||
                (progress !== undefined &&
                  (progress.stage === "downloading" ||
                    progress.stage === "verifying" ||
                    progress.stage === "extracting"));
              const isInstalled = model.status === "installed" && !isBusy;
              const defaultLangCode = model.active_lang_code ?? model.languages[0]?.code ?? null;
              const canActivate =
                isInstalled && !model.active && defaultLangCode !== null && !isJobActive;
              const isConfirmingDelete = pendingDeleteId === model.id && !isJobActive;
              const errorMessage = errorsMap[model.id];
              const pct =
                progress && progress.total_bytes > 0
                  ? Math.min(
                      100,
                      Math.round((progress.bytes_downloaded / progress.total_bytes) * 100),
                    )
                  : 0;

              return (
                <li
                  key={model.id}
                  className={`rounded-xl border bg-panel p-4 transition-colors ${
                    model.active ? "border-accent/60 ring-1 ring-accent/20" : "border-border"
                  }`}
                >
                  <div className="flex flex-col items-stretch justify-between gap-3 sm:flex-row sm:flex-wrap sm:items-start">
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono text-sm font-semibold text-ink">{model.id}</span>
                        {model.architecture ? (
                          <span className="rounded bg-sidebar px-1.5 py-0.5 text-[10px] font-medium text-ink-subtle">
                            {model.architecture}
                          </span>
                        ) : null}
                        {model.status === "installed" ? (
                          <span className="inline-flex items-center gap-1 rounded-full bg-success-soft px-2 py-0.5 text-[11px] font-medium text-success">
                            <CheckCircle2 className="h-3 w-3" aria-hidden="true" />
                            Installed ·{" "}
                            {formatBytes(model.installed_bytes ?? model.compressed_bytes)}
                          </span>
                        ) : (
                          <span className="text-xs text-ink-subtle">
                            {formatBytes(model.compressed_bytes)} download
                          </span>
                        )}
                      </div>

                      <div className="mt-2 flex flex-wrap gap-1.5">
                        {model.languages.map((lang) => {
                          const isSelectedLang =
                            model.active && model.active_lang_code === lang.code;
                          const canSelect = model.status === "installed" && !isBusy && !isJobActive;
                          if (canSelect) {
                            return (
                              <button
                                key={lang.code}
                                type="button"
                                onClick={() => onSelectLanguage(model.id, lang.code)}
                                aria-pressed={isSelectedLang}
                                title={`Use ${lang.name} (${lang.code})`}
                                className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-1 text-xs transition-colors ${
                                  isSelectedLang
                                    ? "border-accent bg-accent text-white"
                                    : "border-border bg-surface text-ink hover:border-accent/50"
                                }`}
                              >
                                <span dir="auto">{lang.native_name}</span>
                                <span
                                  className={`font-mono text-[10px] ${
                                    isSelectedLang ? "text-white/80" : "text-ink-subtle"
                                  }`}
                                >
                                  {lang.code}
                                </span>
                              </button>
                            );
                          }
                          return (
                            <span
                              key={lang.code}
                              className="inline-flex items-center gap-1 rounded-md border border-border bg-surface px-2 py-0.5 text-xs text-ink-muted"
                            >
                              <span dir="auto">{lang.native_name}</span>
                              <span className="font-mono text-[10px] text-ink-subtle">
                                {lang.code}
                              </span>
                            </span>
                          );
                        })}
                      </div>
                    </div>

                    <div className="flex shrink-0 items-center gap-2">
                      {model.active ? (
                        <button
                          type="button"
                          disabled
                          aria-pressed={true}
                          aria-label={`${model.id} is active`}
                          className="inline-flex cursor-default items-center gap-1.5 rounded-lg border border-success/40 bg-success-soft px-2.5 py-1.5 text-xs font-medium text-success"
                        >
                          <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
                          Active
                        </button>
                      ) : (
                        <button
                          type="button"
                          disabled={!canActivate}
                          aria-pressed={false}
                          aria-label={`Activate ${model.id}`}
                          title={
                            isJobActive
                              ? "Stop the active transcription or recording first"
                              : canActivate && defaultLangCode
                                ? `Activate ${model.id} (${defaultLangCode})`
                                : "Install this model first"
                          }
                          onClick={() => {
                            if (canActivate && defaultLangCode) {
                              onSelectLanguage(model.id, defaultLangCode);
                            }
                          }}
                          className={
                            canActivate
                              ? "inline-flex items-center gap-1.5 rounded-lg bg-accent px-3 py-1.5 text-xs font-medium text-white shadow-xs transition-colors hover:bg-accent-hover"
                              : "inline-flex cursor-not-allowed items-center gap-1.5 rounded-lg border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-ink-subtle opacity-50"
                          }
                        >
                          Activate
                        </button>
                      )}
                      {isBusy ? (
                        <button
                          type="button"
                          onClick={() => onCancel(model.id)}
                          className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink hover:border-danger/50 hover:text-danger"
                        >
                          <X className="h-3.5 w-3.5" aria-hidden="true" />
                          Cancel
                        </button>
                      ) : model.status === "installed" ? (
                        isConfirmingDelete ? (
                          <div className="inline-flex items-center gap-1.5">
                            <button
                              type="button"
                              onClick={() => {
                                setPendingDeleteId(null);
                                onDelete(model.id);
                              }}
                              aria-label={`Confirm delete ${model.id}`}
                              className="inline-flex items-center gap-1 rounded-lg bg-danger px-2.5 py-1.5 text-xs font-medium text-white transition-opacity hover:opacity-90"
                            >
                              Confirm
                            </button>
                            <button
                              type="button"
                              onClick={() => setPendingDeleteId(null)}
                              aria-label={`Cancel delete ${model.id}`}
                              className="inline-flex items-center gap-1 rounded-lg border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-ink-muted hover:text-ink"
                            >
                              Cancel
                            </button>
                          </div>
                        ) : (
                          <button
                            type="button"
                            disabled={isJobActive}
                            onClick={() => setPendingDeleteId(model.id)}
                            aria-label={`Delete ${model.id}`}
                            title={
                              isJobActive
                                ? "Stop the active transcription or recording first"
                                : `Delete ${model.id}`
                            }
                            className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-ink-muted transition-colors hover:border-danger/50 hover:bg-danger-soft/40 hover:text-danger disabled:cursor-not-allowed disabled:opacity-50"
                          >
                            <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                            Delete
                          </button>
                        )
                      ) : (
                        <button
                          type="button"
                          onClick={() => onDownload(model.id)}
                          className="inline-flex items-center gap-1.5 rounded-lg bg-accent px-3 py-1.5 text-xs font-medium text-white shadow-xs transition-colors hover:bg-accent-hover"
                        >
                          <Download className="h-3.5 w-3.5" aria-hidden="true" />
                          Install
                        </button>
                      )}
                    </div>
                  </div>

                  {isBusy && progress ? (
                    <div className="mt-3 space-y-1.5">
                      <div className="flex items-center justify-between text-xs">
                        <span className="font-medium text-accent">
                          {formatStageLabel(progress.stage)}...
                        </span>
                        <span className="font-mono text-ink-subtle">
                          {progress.stage === "downloading"
                            ? `${formatBytes(progress.bytes_downloaded)} / ${formatBytes(progress.total_bytes)} (${pct}%)`
                            : formatBytes(progress.total_bytes)}
                        </span>
                      </div>
                      <div className="h-1.5 w-full overflow-hidden rounded-full bg-sidebar">
                        <div
                          className={`h-full rounded-full bg-accent transition-all duration-150 ${
                            progress.stage !== "downloading" ? "animate-pulse" : ""
                          }`}
                          style={{
                            width:
                              progress.stage === "downloading" ? `${Math.max(4, pct)}%` : "100%",
                          }}
                        />
                      </div>
                    </div>
                  ) : null}

                  {errorMessage ? (
                    <div className="mt-3 flex items-start justify-between gap-2 rounded-lg bg-danger-soft/60 px-3 py-2 text-xs text-danger">
                      <span className="flex items-start gap-2">
                        <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                        <span>{friendlyErrorMessage(errorMessage)}</span>
                      </span>
                      <div className="flex shrink-0 items-center gap-2">
                        {model.status !== "installed" && !isBusy ? (
                          <button
                            type="button"
                            onClick={() => onDownload(model.id)}
                            aria-label={`Retry ${model.id}`}
                            className="inline-flex items-center gap-1 font-medium underline underline-offset-2 opacity-90 hover:opacity-100"
                          >
                            <RotateCw className="h-3 w-3" aria-hidden="true" />
                            Retry
                          </button>
                        ) : null}
                        <button
                          type="button"
                          onClick={() => onDismissError(model.id)}
                          aria-label="Dismiss error"
                          className="opacity-75 hover:opacity-100"
                        >
                          <X className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                      </div>
                    </div>
                  ) : null}
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}
