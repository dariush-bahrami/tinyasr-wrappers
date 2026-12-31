import { invoke } from "@tauri-apps/api/core";
import { type UnlistenFn, listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppStateSnapshot,
  DownloadProgress,
  ModelEntry,
  UpdateSettingsPayload,
} from "./types";

export const DOWNLOAD_PROGRESS_EVENT = "model-download-progress";

export function getAppState(): Promise<AppStateSnapshot> {
  return invoke<AppStateSnapshot>("get_app_state");
}

export function listModels(): Promise<ModelEntry[]> {
  return invoke<ModelEntry[]>("list_models");
}

export function downloadModel(packId: string): Promise<void> {
  return invoke<void>("download_model", { packId });
}

export function cancelDownload(packId: string): Promise<boolean> {
  return invoke<boolean>("cancel_download", { packId });
}

export function deleteModel(packId: string): Promise<AppStateSnapshot> {
  return invoke<AppStateSnapshot>("delete_model", { packId });
}

export function selectModelLanguage(packId: string, langCode: string): Promise<AppStateSnapshot> {
  return invoke<AppStateSnapshot>("select_model_language", {
    packId,
    langCode,
  });
}

export function updateSettings(payload: UpdateSettingsPayload): Promise<AppStateSnapshot> {
  return invoke<AppStateSnapshot>("update_settings", { payload });
}

export async function pickModelsDirectory(defaultPath?: string): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Choose TinyASR Models Folder",
    defaultPath,
  });
  return typeof selected === "string" ? selected : null;
}

export function onDownloadProgress(
  handler: (progress: DownloadProgress) => void,
): Promise<UnlistenFn> {
  return listen<DownloadProgress>(DOWNLOAD_PROGRESS_EVENT, (event) => {
    handler(event.payload);
  });
}
