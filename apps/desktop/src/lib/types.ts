export type AssetKind = "asr" | "vad";

export type ModelStatus = "not_installed" | "downloading" | "installed";

export type DownloadStage =
  | "downloading"
  | "verifying"
  | "extracting"
  | "completed"
  | "cancelled"
  | "error";

export type TranscriptionStage =
  | "decoding"
  | "loading_model"
  | "transcribing"
  | "completed"
  | "cancelled"
  | "error";

export type LiveStage = "loading_model" | "listening" | "finalizing" | "completed" | "error";

export type TranscribeInputMode = "file" | "mic";

export interface AudioInputDevice {
  id: string;
  name: string;
  is_default: boolean;
}

export interface LiveTranscriptEvent {
  stage: LiveStage;
  committed_text: string;
  partial_text: string;
  level: number;
  duration_secs: number;
  device_name: string;
  silence_warning: boolean;
  message?: string;
  result?: TranscriptResult;
}

export interface LanguageInfo {
  code: string;
  name: string;
  native_name: string;
}

export interface ModelEntry {
  id: string;
  kind: AssetKind;
  filename: string;
  installed_filename: string;
  compressed_bytes: number;
  installed_bytes: number | null;
  sha256: string;
  architecture: string | null;
  languages: LanguageInfo[];
  status: ModelStatus;
  active: boolean;
  active_lang_code: string | null;
}

export interface AppSettings {
  models_dir: string;
  threads: number;
  selected_pack_id: string | null;
  selected_lang_code: string | null;
}

export interface AppStateSnapshot {
  platform: string;
  settings: AppSettings;
  default_models_dir: string;
  default_threads: number;
  total_disk_bytes: number;
  api_version: number;
  hf_repo: string;
  hf_revision: string;
  runtime_commit: string;
}

export interface DownloadProgress {
  pack_id: string;
  stage: DownloadStage;
  bytes_downloaded: number;
  total_bytes: number;
  message?: string;
}

export interface TranscriptSegment {
  start: number;
  end: number;
  text: string;
}

export interface TranscriptResult {
  file_path: string;
  file_name: string;
  pack_id: string;
  lang_code: string;
  text: string;
  segments: TranscriptSegment[];
  duration_secs: number;
  elapsed_secs: number;
  realtime_factor: number;
  created_at_ms: number;
}

export interface TranscriptionProgress {
  stage: TranscriptionStage;
  progress: number;
  position_secs: number;
  duration_secs: number;
  file_name: string;
  message?: string;
  result?: TranscriptResult;
}

export interface UpdateSettingsPayload {
  models_dir?: string;
  threads?: number;
  reset_models_dir?: boolean;
}

export type NavTab = "transcribe" | "models" | "settings";
export type ModelFilter = "all" | "installed" | "en" | "fa";
