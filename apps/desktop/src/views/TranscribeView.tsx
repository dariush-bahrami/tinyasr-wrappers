import { ArrowRight, AudioLines, FileAudio, Mic } from "lucide-react";
import type { LanguageInfo, ModelEntry } from "../lib/types";

interface TranscribeViewProps {
  activeModel: ModelEntry | null;
  activeLanguage: LanguageInfo | null;
  onGoToModels: () => void;
}

export function TranscribeView({ activeModel, activeLanguage, onGoToModels }: TranscribeViewProps) {
  return (
    <div className="flex h-full flex-col gap-6 p-6">
      <header className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-ink">Transcribe</h1>
          <p className="mt-1 text-sm text-ink-muted">
            Offline speech recognition running locally on your Mac.
          </p>
        </div>
        {activeModel && activeLanguage ? (
          <button
            type="button"
            onClick={onGoToModels}
            className="inline-flex items-center gap-2 rounded-full border border-border bg-panel px-3 py-1.5 text-xs font-medium text-ink transition-colors hover:border-accent/50"
          >
            <span className="h-2 w-2 rounded-full bg-success" aria-hidden="true" />
            <span>{activeModel.id}</span>
            <span className="text-ink-subtle">·</span>
            <span dir="auto">{activeLanguage.native_name}</span>
            <span className="font-mono text-[11px] text-ink-subtle">({activeLanguage.code})</span>
          </button>
        ) : null}
      </header>

      <section className="flex flex-1 flex-col items-center justify-center rounded-2xl border border-dashed border-border bg-panel/70 p-10 text-center">
        <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-accent-soft text-accent">
          <AudioLines className="h-6 w-6" aria-hidden="true" />
        </div>
        <h2 className="mt-4 text-base font-semibold text-ink">
          File transcription and live mic arrive next
        </h2>
        <p className="mt-2 max-w-md text-sm leading-relaxed text-ink-muted">
          This build sets up the desktop shell and on-demand model manager. Drag-and-drop audio
          files land in Phase 3, and live microphone streaming lands in Phase 4.
        </p>

        <div className="mt-6 grid w-full max-w-lg grid-cols-1 gap-3 sm:grid-cols-2">
          <div className="flex items-start gap-3 rounded-xl border border-border bg-surface p-3.5 text-left">
            <FileAudio className="mt-0.5 h-4 w-4 shrink-0 text-ink-subtle" aria-hidden="true" />
            <div>
              <div className="text-xs font-semibold text-ink">Phase 3 · Audio Files</div>
              <div className="mt-0.5 text-xs text-ink-subtle">
                MP3, M4A, AAC, OGG, FLAC, WAV decoded locally
              </div>
            </div>
          </div>
          <div className="flex items-start gap-3 rounded-xl border border-border bg-surface p-3.5 text-left">
            <Mic className="mt-0.5 h-4 w-4 shrink-0 text-ink-subtle" aria-hidden="true" />
            <div>
              <div className="text-xs font-semibold text-ink">Phase 4 · Live Mic</div>
              <div className="mt-0.5 text-xs text-ink-subtle">
                Real-time partials with pause re-decoding
              </div>
            </div>
          </div>
        </div>

        <div className="mt-6">
          {activeModel && activeLanguage ? (
            <div className="rounded-lg bg-success-soft px-3.5 py-2 text-xs font-medium text-success">
              Ready for Phase 3: <span className="font-semibold">{activeModel.id}</span> ·{" "}
              <span dir="auto">{activeLanguage.native_name}</span> ({activeLanguage.code})
            </div>
          ) : (
            <button
              type="button"
              onClick={onGoToModels}
              className="inline-flex items-center gap-2 rounded-lg bg-accent px-4 py-2 text-sm font-medium text-white shadow-xs transition-colors hover:bg-accent-hover"
            >
              Download a model
              <ArrowRight className="h-4 w-4" aria-hidden="true" />
            </button>
          )}
        </div>
      </section>
    </div>
  );
}
