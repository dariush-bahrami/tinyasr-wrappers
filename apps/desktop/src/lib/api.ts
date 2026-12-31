import { invoke } from "@tauri-apps/api/core";
import { type UnlistenFn, listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open, save } from "@tauri-apps/plugin-dialog";
import { SUPPORTED_AUDIO_EXTENSIONS, defaultTranscriptFilename } from "./format";
import type {
  AppStateSnapshot,
  AudioInputDevice,
  DownloadProgress,
  LiveTranscriptEvent,
  ModelEntry,
  TranscriptionProgress,
  UpdateSettingsPayload,
} from "./types";

export const DOWNLOAD_PROGRESS_EVENT = "model-download-progress";
export const TRANSCRIPTION_PROGRESS_EVENT = "transcription-progress";
export const LIVE_TRANSCRIPTION_EVENT = "live-transcription-event";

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

export function openModelsFolder(): Promise<void> {
  return invoke<void>("open_models_folder");
}

export function transcribeFile(filePath: string): Promise<void> {
  return invoke<void>("transcribe_file", { filePath });
}

export function cancelTranscription(): Promise<boolean> {
  return invoke<boolean>("cancel_transcription");
}

export function listInputDevices(): Promise<AudioInputDevice[]> {
  return invoke<AudioInputDevice[]>("list_input_devices");
}

export function startLiveTranscription(deviceId?: string | null): Promise<void> {
  return invoke<void>("start_live_transcription", { deviceId: deviceId ?? null });
}

export function stopLiveTranscription(): Promise<boolean> {
  return invoke<boolean>("stop_live_transcription");
}

export function writeTranscriptFile(path: string, content: string): Promise<void> {
  return invoke<void>("write_transcript_file", { path, content });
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

export async function pickAudioFile(): Promise<string | null> {
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Choose Audio File to Transcribe",
    filters: [
      {
        name: "Audio Files",
        extensions: [...SUPPORTED_AUDIO_EXTENSIONS],
      },
    ],
  });
  return typeof selected === "string" ? selected : null;
}

export async function saveTranscriptTxt(
  audioFileName: string,
  content: string,
): Promise<string | null> {
  const target = await save({
    title: "Save Transcript",
    defaultPath: defaultTranscriptFilename(audioFileName),
    filters: [{ name: "Text File", extensions: ["txt"] }],
  });
  if (!target) {
    return null;
  }
  await writeTranscriptFile(target, content);
  return target;
}

export function onDownloadProgress(
  handler: (progress: DownloadProgress) => void,
): Promise<UnlistenFn> {
  return listen<DownloadProgress>(DOWNLOAD_PROGRESS_EVENT, (event) => {
    handler(event.payload);
  });
}

export function onTranscriptionProgress(
  handler: (progress: TranscriptionProgress) => void,
): Promise<UnlistenFn> {
  return listen<TranscriptionProgress>(TRANSCRIPTION_PROGRESS_EVENT, (event) => {
    handler(event.payload);
  });
}

export function onLiveTranscriptionEvent(
  handler: (event: LiveTranscriptEvent) => void,
): Promise<UnlistenFn> {
  return listen<LiveTranscriptEvent>(LIVE_TRANSCRIPTION_EVENT, (event) => {
    handler(event.payload);
  });
}

export function onNativeFileDrop(handlers: {
  onEnter?: () => void;
  onLeave?: () => void;
  onDrop: (paths: string[]) => void;
}): Promise<UnlistenFn> {
  return getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === "enter" || event.payload.type === "over") {
      handlers.onEnter?.();
    } else if (event.payload.type === "leave") {
      handlers.onLeave?.();
    } else if (event.payload.type === "drop") {
      handlers.onLeave?.();
      handlers.onDrop(event.payload.paths);
    }
  });
}
