import {
  AlertCircle,
  ArrowRight,
  Check,
  Clock,
  Copy,
  Download,
  FileAudio,
  Mic,
  RefreshCw,
  RotateCcw,
  Square,
  X,
} from "lucide-react";
import { useEffect, useState } from "react";
import {
  formatDuration,
  formatTimestamp,
  formatTranscriptOutput,
  formatTranscriptionStage,
} from "../lib/format";
import type {
  AudioInputDevice,
  LanguageInfo,
  LiveTranscriptEvent,
  ModelEntry,
  TranscribeInputMode,
  TranscriptResult,
  TranscriptionProgress,
} from "../lib/types";

interface TranscribeViewProps {
  platform?: string;
  activeModel: ModelEntry | null;
  activeLanguage: LanguageInfo | null;
  inputMode: TranscribeInputMode;
  onChangeInputMode: (mode: TranscribeInputMode) => void;
  inputDevices: AudioInputDevice[];
  selectedDeviceId: string | null;
  loadingDevices: boolean;
  onSelectDevice: (deviceId: string) => void;
  onRefreshDevices: () => void;
  progress: TranscriptionProgress | null;
  liveEvent: LiveTranscriptEvent | null;
  result: TranscriptResult | null;
  error: string | null;
  isDragOver: boolean;
  onPickFile: () => void;
  onStartLive: (deviceId: string | null) => void;
  onStopLive: () => void;
  onCancel: () => void;
  onCopy: (content: string) => Promise<void>;
  onSaveTxt: (fileName: string, content: string) => Promise<void>;
  onClear: () => void;
  onDismissError: () => void;
  onGoToModels: () => void;
}

export function TranscribeView({
  platform = "macos",
  activeModel,
  activeLanguage,
  inputMode,
  onChangeInputMode,
  inputDevices,
  selectedDeviceId,
  loadingDevices,
  onSelectDevice,
  onRefreshDevices,
  progress,
  liveEvent,
  result,
  error,
  isDragOver,
  onPickFile,
  onStartLive,
  onStopLive,
  onCancel,
  onCopy,
  onSaveTxt,
  onClear,
  onDismissError,
  onGoToModels,
}: TranscribeViewProps) {
  const [showTimestamps, setShowTimestamps] = useState(false);
  const [copied, setCopied] = useState(false);

  const isFileBusy =
    progress !== null &&
    (progress.stage === "decoding" ||
      progress.stage === "loading_model" ||
      progress.stage === "transcribing");

  const isLiveBusy =
    liveEvent !== null &&
    (liveEvent.stage === "loading_model" ||
      liveEvent.stage === "listening" ||
      liveEvent.stage === "finalizing");

  useEffect(() => {
    if (!copied) {
      return;
    }
    const timer = window.setTimeout(() => setCopied(false), 1800);
    return () => window.clearTimeout(timer);
  }, [copied]);

  const handleCopy = async () => {
    if (!result) {
      return;
    }
    await onCopy(formatTranscriptOutput(result, showTimestamps));
    setCopied(true);
  };

  const handleSave = async () => {
    if (!result) {
      return;
    }
    await onSaveTxt(result.file_name, formatTranscriptOutput(result, showTimestamps));
  };

  const pct =
    progress && progress.stage === "transcribing"
      ? Math.min(100, Math.max(2, Math.round(progress.progress * 100)))
      : 100;

  const isAndroid = platform === "android";
  const micPermissionSettings = isAndroid
    ? "Android Settings → Apps → TinyASR → Permissions → Microphone"
    : "System Settings → Privacy & Security → Microphone";

  const meterPct = liveEvent ? Math.min(100, Math.max(0, Math.round(liveEvent.level * 100))) : 0;

  return (
    <div className="flex h-full flex-col gap-4 overflow-y-auto p-4 md:gap-5 md:overflow-hidden md:p-6">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-ink">Transcribe</h1>
          <p className="mt-1 text-sm text-ink-muted">
            {isAndroid
              ? "Offline speech recognition running locally on your device."
              : "Offline speech recognition running locally on your Mac."}
          </p>
        </div>

        {activeModel && activeLanguage ? (
          <button
            type="button"
            disabled={isLiveBusy || isFileBusy}
            onClick={onGoToModels}
            className="inline-flex items-center gap-2 rounded-full border border-border bg-panel px-3 py-1.5 text-xs font-medium text-ink transition-colors hover:border-accent/50 disabled:cursor-not-allowed disabled:opacity-60"
          >
            <span className="h-2 w-2 rounded-full bg-success" aria-hidden="true" />
            <span className="font-mono">{activeModel.id}</span>
            <span className="text-ink-subtle">·</span>
            <span dir="auto">{activeLanguage.native_name}</span>
            <span className="font-mono text-[11px] text-ink-subtle">({activeLanguage.code})</span>
          </button>
        ) : null}
      </header>

      {error ? (
        <div className="flex items-start justify-between gap-3 rounded-xl border border-danger/30 bg-danger-soft/50 px-4 py-3 text-xs text-danger">
          <span className="flex items-start gap-2">
            <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
            <span>{error}</span>
          </span>
          <button
            type="button"
            onClick={onDismissError}
            aria-label="Dismiss error"
            className="shrink-0 opacity-75 hover:opacity-100"
          >
            <X className="h-4 w-4" aria-hidden="true" />
          </button>
        </div>
      ) : null}

      {!activeModel || !activeLanguage ? (
        <section className="flex flex-1 flex-col items-center justify-center rounded-2xl border border-dashed border-border bg-panel/70 p-10 text-center">
          <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-accent-soft text-accent">
            <FileAudio className="h-6 w-6" aria-hidden="true" />
          </div>
          <h2 className="mt-4 text-base font-semibold text-ink">Select a model to get started</h2>
          <p className="mt-2 max-w-md text-sm text-ink-muted">
            Download a TinyASR language pack and pick one language variant before transcribing audio
            or recording from your microphone.
          </p>
          <button
            type="button"
            onClick={onGoToModels}
            className="mt-6 inline-flex items-center gap-2 rounded-lg bg-accent px-4 py-2 text-sm font-medium text-white shadow-xs transition-colors hover:bg-accent-hover"
          >
            Download a model
            <ArrowRight className="h-4 w-4" aria-hidden="true" />
          </button>
        </section>
      ) : isLiveBusy && liveEvent ? (
        <section className="flex min-h-0 flex-1 flex-col gap-4 rounded-2xl border border-border bg-panel p-5">
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border pb-4">
            <div className="flex min-w-0 items-center gap-3">
              <span
                className={`h-3 w-3 shrink-0 rounded-full ${
                  liveEvent.stage === "listening"
                    ? "animate-pulse bg-danger"
                    : "animate-pulse bg-accent"
                }`}
                aria-hidden="true"
              />
              <div className="min-w-0">
                <div className="flex items-center gap-2 text-sm font-semibold text-ink">
                  <span>
                    {liveEvent.stage === "loading_model"
                      ? "Loading model..."
                      : liveEvent.stage === "finalizing"
                        ? "Finalizing..."
                        : "Listening..."}
                  </span>
                  <span className="font-mono text-xs font-normal text-ink-subtle">
                    {formatTimestamp(liveEvent.duration_secs)}
                  </span>
                </div>
                <div className="truncate text-xs text-ink-subtle">{liveEvent.device_name}</div>
              </div>
            </div>

            <div className="flex items-center gap-3">
              <div
                className="flex w-28 items-center gap-1.5"
                title="Microphone input level"
                aria-label="Microphone input level"
                role="meter"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={meterPct}
              >
                <Mic className="h-3.5 w-3.5 shrink-0 text-ink-subtle" aria-hidden="true" />
                <div className="h-2 flex-1 overflow-hidden rounded-full bg-sidebar">
                  <div
                    className={`h-full rounded-full transition-all duration-75 ${
                      meterPct > 75 ? "bg-success" : "bg-accent"
                    }`}
                    style={{ width: `${meterPct}%` }}
                  />
                </div>
              </div>

              <button
                type="button"
                disabled={liveEvent.stage === "finalizing"}
                onClick={onStopLive}
                className="inline-flex items-center gap-1.5 rounded-lg bg-danger px-3.5 py-2 text-xs font-medium text-white shadow-xs transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
              >
                <Square className="h-3 w-3 fill-current" aria-hidden="true" />
                Stop
              </button>
            </div>
          </div>

          {liveEvent.silence_warning ? (
            <div className="flex items-start gap-2 rounded-xl border border-warning/40 bg-warning-soft/60 px-3.5 py-2.5 text-xs text-ink">
              <AlertCircle className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden="true" />
              <span>
                No microphone audio detected. Check that your mic isn&apos;t muted and that TinyASR
                is allowed in <strong>{micPermissionSettings}</strong>.
              </span>
            </div>
          ) : null}

          <div className="min-h-0 flex-1 overflow-y-auto rounded-xl bg-surface p-5">
            {liveEvent.committed_text.length === 0 && liveEvent.partial_text.length === 0 ? (
              <p className="text-sm italic text-ink-subtle">Start speaking…</p>
            ) : (
              <p
                dir="auto"
                className="text-[15px] leading-8 text-ink select-text whitespace-pre-wrap"
              >
                <span>{liveEvent.committed_text}</span>
                {liveEvent.committed_text.length > 0 && liveEvent.partial_text.length > 0
                  ? " "
                  : null}
                {liveEvent.partial_text.length > 0 ? (
                  <span className="italic text-ink-subtle">{liveEvent.partial_text}</span>
                ) : null}
              </p>
            )}
          </div>
        </section>
      ) : isFileBusy && progress ? (
        <section className="flex flex-1 flex-col items-center justify-center rounded-2xl border border-border bg-panel p-10 text-center">
          <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-accent-soft text-accent">
            <FileAudio className="h-6 w-6 animate-pulse" aria-hidden="true" />
          </div>
          <h2 className="mt-4 text-base font-semibold text-ink">
            {formatTranscriptionStage(progress.stage)}...
          </h2>
          <p className="mt-1 max-w-md truncate font-mono text-xs text-ink-subtle">
            {progress.file_name}
          </p>

          <div className="mt-6 w-full max-w-md space-y-2">
            <div className="h-2 w-full overflow-hidden rounded-full bg-sidebar">
              <div
                className={`h-full rounded-full bg-accent transition-all duration-200 ${
                  progress.stage !== "transcribing" ? "animate-pulse" : ""
                }`}
                style={{ width: `${pct}%` }}
              />
            </div>
            <div className="flex items-center justify-between font-mono text-[11px] text-ink-subtle">
              <span>
                {progress.duration_secs > 0
                  ? `${formatDuration(progress.position_secs)} / ${formatDuration(progress.duration_secs)}`
                  : "Preparing..."}
              </span>
              <span>{progress.stage === "transcribing" ? `${pct}%` : ""}</span>
            </div>
          </div>

          <button
            type="button"
            onClick={onCancel}
            className="mt-6 inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-4 py-2 text-xs font-medium text-ink transition-colors hover:border-danger/50 hover:text-danger"
          >
            <X className="h-3.5 w-3.5" aria-hidden="true" />
            Cancel
          </button>
        </section>
      ) : result ? (
        <section className="flex min-h-0 flex-1 flex-col gap-3 rounded-2xl border border-border bg-panel p-5">
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border pb-3">
            <div className="min-w-0">
              <div className="truncate text-sm font-semibold text-ink">{result.file_name}</div>
              <div className="mt-0.5 flex flex-wrap items-center gap-2 font-mono text-[11px] text-ink-subtle">
                <span>{formatDuration(result.duration_secs)} audio</span>
                <span>·</span>
                <span>{result.elapsed_secs.toFixed(2)} s</span>
                <span>·</span>
                <span className="font-semibold text-success">
                  {result.realtime_factor.toFixed(1)}× RT
                </span>
                <span>·</span>
                <span>
                  {result.pack_id} ({result.lang_code})
                </span>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={() => setShowTimestamps((v) => !v)}
                aria-pressed={showTimestamps}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition-colors ${
                  showTimestamps
                    ? "border-accent bg-accent-soft text-accent"
                    : "border-border bg-surface text-ink-muted hover:text-ink"
                }`}
              >
                <Clock className="h-3.5 w-3.5" aria-hidden="true" />
                Timestamps
              </button>
              <button
                type="button"
                onClick={handleCopy}
                className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-ink transition-colors hover:border-accent/50"
              >
                {copied ? (
                  <>
                    <Check className="h-3.5 w-3.5 text-success" aria-hidden="true" />
                    Copied
                  </>
                ) : (
                  <>
                    <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                    Copy
                  </>
                )}
              </button>
              <button
                type="button"
                onClick={handleSave}
                className="inline-flex items-center gap-1.5 rounded-lg bg-accent px-3 py-1.5 text-xs font-medium text-white shadow-xs transition-colors hover:bg-accent-hover"
              >
                <Download className="h-3.5 w-3.5" aria-hidden="true" />
                Save .txt
              </button>
              <button
                type="button"
                onClick={onClear}
                className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-ink-muted transition-colors hover:text-ink"
              >
                <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
                New
              </button>
            </div>
          </div>

          <div className="min-h-0 flex-1 overflow-y-auto rounded-xl bg-surface p-5">
            {result.text.trim().length === 0 ? (
              <p className="text-sm italic text-ink-subtle">No speech detected.</p>
            ) : showTimestamps && result.segments.length > 0 ? (
              <ul className="space-y-3">
                {result.segments.map((seg, idx) => (
                  <li
                    key={`${seg.start}-${idx}`}
                    className="grid grid-cols-[56px_1fr] items-baseline gap-3"
                  >
                    <span className="font-mono text-xs text-ink-subtle">
                      [{formatTimestamp(seg.start)}]
                    </span>
                    <p
                      dir="auto"
                      className="text-[15px] leading-relaxed text-ink select-text whitespace-pre-wrap"
                    >
                      {seg.text}
                    </p>
                  </li>
                ))}
              </ul>
            ) : (
              <p
                dir="auto"
                className="text-[15px] leading-8 text-ink select-text whitespace-pre-wrap"
              >
                {result.text}
              </p>
            )}
          </div>
        </section>
      ) : (
        <div className="flex flex-1 flex-col gap-4">
          <div
            className="inline-flex w-fit items-center gap-1 rounded-lg border border-border bg-panel p-1"
            role="tablist"
            aria-label="Input mode"
          >
            <button
              type="button"
              role="tab"
              aria-selected={inputMode === "file"}
              onClick={() => onChangeInputMode("file")}
              className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors ${
                inputMode === "file"
                  ? "bg-accent text-white shadow-xs"
                  : "text-ink-muted hover:bg-sidebar hover:text-ink"
              }`}
            >
              <FileAudio className="h-3.5 w-3.5" aria-hidden="true" />
              File
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={inputMode === "mic"}
              onClick={() => onChangeInputMode("mic")}
              className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors ${
                inputMode === "mic"
                  ? "bg-accent text-white shadow-xs"
                  : "text-ink-muted hover:bg-sidebar hover:text-ink"
              }`}
            >
              <Mic className="h-3.5 w-3.5" aria-hidden="true" />
              Microphone
            </button>
          </div>

          {inputMode === "file" ? (
            <section
              className={`flex flex-1 flex-col items-center justify-center rounded-2xl border-2 border-dashed p-6 text-center transition-colors md:p-10 ${
                !isAndroid && isDragOver
                  ? "border-accent bg-accent-soft/30"
                  : "border-border bg-panel/70 hover:border-accent/40"
              }`}
            >
              <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-accent-soft text-accent">
                <FileAudio className="h-7 w-7" aria-hidden="true" />
              </div>
              <h2 className="mt-4 text-base font-semibold text-ink">
                {isAndroid
                  ? "Transcribe an audio file"
                  : isDragOver
                    ? "Drop audio file to transcribe"
                    : "Drop an audio file here"}
              </h2>
              <p className="mt-1.5 text-sm text-ink-muted">
                Supports WAV, MP3, M4A, AAC, OGG (Vorbis), and FLAC — processed 100% locally.
              </p>
              <button
                type="button"
                onClick={onPickFile}
                className="mt-6 inline-flex min-h-[42px] items-center gap-2 rounded-lg bg-accent px-5 py-2.5 text-sm font-medium text-white shadow-xs transition-colors hover:bg-accent-hover"
              >
                Choose Audio File
              </button>
            </section>
          ) : (
            <section className="flex flex-1 flex-col items-center justify-center rounded-2xl border border-border bg-panel/70 p-6 text-center md:p-10">
              <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-accent-soft text-accent">
                <Mic className="h-7 w-7" aria-hidden="true" />
              </div>
              <h2 className="mt-4 text-base font-semibold text-ink">Record from microphone</h2>
              <p className="mt-1.5 max-w-md text-sm text-ink-muted">
                {isAndroid
                  ? "Speak naturally — live captions appear as you talk, processed 100% locally. Audio never leaves your device."
                  : "Speak naturally — live captions appear as you talk, processed 100% locally. Audio never leaves your Mac."}
              </p>

              <div className="mt-6 flex w-full max-w-sm items-center gap-2">
                <select
                  aria-label="Microphone device"
                  value={selectedDeviceId ?? ""}
                  onChange={(e) => onSelectDevice(e.target.value)}
                  disabled={loadingDevices || inputDevices.length === 0}
                  className="min-w-0 flex-1 rounded-lg border border-border bg-surface px-3 py-2 text-xs text-ink focus:border-accent focus:outline-none disabled:opacity-60"
                >
                  {inputDevices.length === 0 ? (
                    <option value="">
                      {loadingDevices ? "Detecting microphones..." : "No microphone found"}
                    </option>
                  ) : (
                    inputDevices.map((device) => (
                      <option key={device.id} value={device.id}>
                        {device.is_default ? `${device.name} (Default)` : device.name}
                      </option>
                    ))
                  )}
                </select>
                <button
                  type="button"
                  onClick={onRefreshDevices}
                  disabled={loadingDevices}
                  aria-label="Refresh microphones"
                  title="Refresh microphone list"
                  className="inline-flex h-[34px] w-[34px] shrink-0 items-center justify-center rounded-lg border border-border bg-surface text-ink-muted transition-colors hover:border-accent/50 hover:text-ink disabled:opacity-50"
                >
                  <RefreshCw
                    className={`h-3.5 w-3.5 ${loadingDevices ? "animate-spin" : ""}`}
                    aria-hidden="true"
                  />
                </button>
              </div>

              <button
                type="button"
                disabled={inputDevices.length === 0 && !loadingDevices}
                onClick={() => onStartLive(selectedDeviceId)}
                className="mt-6 inline-flex items-center gap-2 rounded-lg bg-accent px-5 py-2.5 text-sm font-medium text-white shadow-xs transition-colors hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-50"
              >
                <Mic className="h-4 w-4" aria-hidden="true" />
                Start Recording
              </button>
            </section>
          )}
        </div>
      )}
    </div>
  );
}
