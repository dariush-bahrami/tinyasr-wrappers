import type {
  DownloadStage,
  ModelEntry,
  ModelFilter,
  TranscriptResult,
  TranscriptionStage,
} from "./types";

export const SUPPORTED_AUDIO_EXTENSIONS = ["wav", "mp3", "m4a", "aac", "ogg", "flac"] as const;

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return "0 B";
  }
  const units = ["B", "KiB", "MiB", "GiB"];
  let value = bytes;
  let idx = 0;
  while (value >= 1024 && idx < units.length - 1) {
    value /= 1024;
    idx += 1;
  }
  const decimals = idx === 0 ? 0 : value >= 100 ? 0 : 1;
  return `${value.toFixed(decimals)} ${units[idx]}`;
}

export function formatTimestamp(secs: number): string {
  if (!Number.isFinite(secs) || secs < 0) {
    return "00:00";
  }
  const total = Math.floor(secs);
  const hours = Math.floor(total / 3600);
  const mins = Math.floor((total % 3600) / 60);
  const rem = total % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  if (hours > 0) {
    return `${pad(hours)}:${pad(mins)}:${pad(rem)}`;
  }
  return `${pad(mins)}:${pad(rem)}`;
}

export function formatDuration(secs: number): string {
  if (!Number.isFinite(secs) || secs < 0) {
    return "0.0 s";
  }
  if (secs < 60) {
    return `${secs.toFixed(1)} s`;
  }
  return formatTimestamp(secs);
}

export function formatStageLabel(stage: DownloadStage): string {
  switch (stage) {
    case "downloading":
      return "Downloading";
    case "verifying":
      return "Verifying checksum";
    case "extracting":
      return "Extracting";
    case "completed":
      return "Installed";
    case "cancelled":
      return "Cancelled";
    case "error":
      return "Failed";
  }
}

export function formatTranscriptionStage(stage: TranscriptionStage): string {
  switch (stage) {
    case "decoding":
      return "Decoding audio";
    case "loading_model":
      return "Loading model";
    case "transcribing":
      return "Transcribing";
    case "completed":
      return "Complete";
    case "cancelled":
      return "Cancelled";
    case "error":
      return "Failed";
  }
}

export function isSupportedAudioFile(path: string): boolean {
  const lower = path.trim().toLowerCase();
  return SUPPORTED_AUDIO_EXTENSIONS.some((ext) => lower.endsWith(`.${ext}`));
}

export function defaultTranscriptFilename(audioFileName: string): string {
  const dot = audioFileName.lastIndexOf(".");
  const stem = dot > 0 ? audioFileName.slice(0, dot) : audioFileName;
  return `${stem || "transcript"}.txt`;
}

export function formatTranscriptOutput(result: TranscriptResult, showTimestamps: boolean): string {
  if (!showTimestamps || result.segments.length === 0) {
    return result.text;
  }
  return result.segments.map((seg) => `[${formatTimestamp(seg.start)}] ${seg.text}`).join("\n");
}

export function filterModels(
  models: ModelEntry[],
  filter: ModelFilter,
  query: string,
): ModelEntry[] {
  const normalizedQuery = query.trim().toLowerCase();
  return models.filter((model) => {
    if (model.kind !== "asr") {
      return false;
    }
    if (filter === "installed" && model.status !== "installed") {
      return false;
    }
    if (filter === "en" && !model.languages.some((l) => l.code === "en")) {
      return false;
    }
    if (filter === "fa" && !model.languages.some((l) => l.code === "fa")) {
      return false;
    }
    if (!normalizedQuery) {
      return true;
    }
    if (model.id.toLowerCase().includes(normalizedQuery)) {
      return true;
    }
    if (model.architecture?.toLowerCase().includes(normalizedQuery)) {
      return true;
    }
    return model.languages.some(
      (lang) =>
        lang.code.toLowerCase().includes(normalizedQuery) ||
        lang.name.toLowerCase().includes(normalizedQuery) ||
        lang.native_name.toLowerCase().includes(normalizedQuery),
    );
  });
}

export function friendlyErrorMessage(err: unknown): string {
  const raw = err instanceof Error ? err.message : String(err);
  if (raw.toLowerCase().includes("checksum mismatch")) {
    return "Download integrity check failed. The partial file was removed—please try again.";
  }
  if (raw.toLowerCase().includes("network error")) {
    return "Could not reach HuggingFace. Check your internet connection and retry.";
  }
  return raw;
}
