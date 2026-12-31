export type AssetKind = "asr" | "vad";

export type ModelStatus = "not_installed" | "downloading" | "installed";

export type DownloadStage =
  | "downloading"
  | "verifying"
  | "extracting"
  | "completed"
  | "cancelled"
  | "error";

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

export interface UpdateSettingsPayload {
  models_dir?: string;
  threads?: number;
  reset_models_dir?: boolean;
}

export type NavTab = "transcribe" | "models" | "settings";
export type ModelFilter = "all" | "installed" | "en" | "fa";
