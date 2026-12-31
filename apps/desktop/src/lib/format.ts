import type { DownloadStage, ModelEntry, ModelFilter } from "./types";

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
