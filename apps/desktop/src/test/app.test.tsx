import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { Sidebar } from "../components/Sidebar";
import {
  filterModels,
  formatBytes,
  formatStageLabel,
  formatTimestamp,
  formatTranscriptOutput,
  isSupportedAudioFile,
} from "../lib/format";
import type {
  AppStateSnapshot,
  AudioInputDevice,
  ModelEntry,
  TranscriptResult,
} from "../lib/types";
import { ModelsView } from "../views/ModelsView";
import { SettingsView } from "../views/SettingsView";
import { TranscribeView } from "../views/TranscribeView";

const SAMPLE_MODELS: ModelEntry[] = [
  {
    id: "silero_vad",
    kind: "vad",
    filename: "silero_vad.onnx.gz",
    installed_filename: "silero_vad.onnx",
    compressed_bytes: 1_936_861,
    installed_bytes: null,
    sha256: "a".repeat(64),
    architecture: "Silero VAD",
    languages: [],
    status: "not_installed",
    active: false,
    active_lang_code: null,
  },
  {
    id: "fa",
    kind: "asr",
    filename: "fa.tzf.gz",
    installed_filename: "fa.tzf",
    compressed_bytes: 35_815_690,
    installed_bytes: null,
    sha256: "b".repeat(64),
    architecture: "Zapformer",
    languages: [{ code: "fa", name: "Persian", native_name: "فارسی" }],
    status: "not_installed",
    active: false,
    active_lang_code: null,
  },
  {
    id: "en-fa",
    kind: "asr",
    filename: "en-fa.tzf.gz",
    installed_filename: "en-fa.tzf",
    compressed_bytes: 30_111_631,
    installed_bytes: 34_600_000,
    sha256: "c".repeat(64),
    architecture: "Zipformer",
    languages: [
      { code: "en", name: "English", native_name: "English" },
      { code: "fa", name: "Persian", native_name: "فارسی" },
    ],
    status: "installed",
    active: true,
    active_lang_code: "fa",
  },
];

const SAMPLE_RESULT: TranscriptResult = {
  file_path: "/tmp/sample.wav",
  file_name: "sample.wav",
  pack_id: "en-fa",
  lang_code: "fa",
  text: "سلام دنیا. این تست است.",
  segments: [
    { start: 0, end: 1.4, text: "سلام دنیا." },
    { start: 2.0, end: 3.5, text: "این تست است." },
  ],
  duration_secs: 4.2,
  elapsed_secs: 0.14,
  realtime_factor: 30.0,
  created_at_ms: 1000,
};

describe("format helpers", () => {
  it("formats byte sizes and timestamps cleanly", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1024 * 1024)).toBe("1.0 MiB");
    expect(formatBytes(35_815_690)).toBe("34.2 MiB");
    expect(formatTimestamp(0)).toBe("00:00");
    expect(formatTimestamp(75.8)).toBe("01:15");
    expect(formatTimestamp(3661)).toBe("01:01:01");
  });

  it("checks supported audio extensions", () => {
    expect(isSupportedAudioFile("voice.wav")).toBe(true);
    expect(isSupportedAudioFile("podcast.MP3")).toBe(true);
    expect(isSupportedAudioFile("memo.m4a")).toBe(true);
    expect(isSupportedAudioFile("notes.pdf")).toBe(false);
  });

  it("formats plain vs timestamped transcript output", () => {
    expect(formatTranscriptOutput(SAMPLE_RESULT, false)).toBe("سلام دنیا. این تست است.");
    expect(formatTranscriptOutput(SAMPLE_RESULT, true)).toBe(
      "[00:00] سلام دنیا.\n[00:02] این تست است.",
    );
  });

  it("maps download stages to friendly labels", () => {
    expect(formatStageLabel("downloading")).toBe("Downloading");
    expect(formatStageLabel("verifying")).toBe("Verifying checksum");
    expect(formatStageLabel("extracting")).toBe("Extracting");
  });

  it("filters models by status, language code, and Persian native name", () => {
    expect(filterModels(SAMPLE_MODELS, "all", "").map((m) => m.id)).toEqual(["fa", "en-fa"]);
    expect(filterModels(SAMPLE_MODELS, "installed", "").map((m) => m.id)).toEqual(["en-fa"]);
    expect(filterModels(SAMPLE_MODELS, "en", "").map((m) => m.id)).toEqual(["en-fa"]);
    expect(filterModels(SAMPLE_MODELS, "all", "فارسی").map((m) => m.id)).toEqual(["fa", "en-fa"]);
    expect(filterModels(SAMPLE_MODELS, "all", "zapformer").map((m) => m.id)).toEqual(["fa"]);
  });
});

describe("ModelsView", () => {
  it("supports single-language selection on installed packs and shows progress", () => {
    const onSelectLanguage = vi.fn();
    const onCancel = vi.fn();

    render(
      <ModelsView
        models={SAMPLE_MODELS}
        progressMap={{
          fa: {
            pack_id: "fa",
            stage: "verifying",
            bytes_downloaded: 35_815_690,
            total_bytes: 35_815_690,
          },
        }}
        errorsMap={{}}
        onDownload={vi.fn()}
        onCancel={onCancel}
        onDelete={vi.fn()}
        onSelectLanguage={onSelectLanguage}
        onDismissError={vi.fn()}
      />,
    );

    expect(screen.getByText("Verifying checksum...")).toBeInTheDocument();
    const enButton = screen.getByRole("button", { name: /English\s+en/i });
    fireEvent.click(enButton);
    expect(onSelectLanguage).toHaveBeenCalledWith("en-fa", "en");

    fireEvent.click(screen.getByRole("button", { name: /Cancel/i }));
    expect(onCancel).toHaveBeenCalledWith("fa");
  });

  it("shows Activate button disabled until installed and activates inactive installed packs", () => {
    const onSelectLanguage = vi.fn();
    const models: ModelEntry[] = [
      { ...SAMPLE_MODELS[1], status: "not_installed", active: false, active_lang_code: null },
      { ...SAMPLE_MODELS[2], status: "installed", active: false, active_lang_code: null },
    ];

    render(
      <ModelsView
        models={models}
        progressMap={{}}
        errorsMap={{}}
        onDownload={vi.fn()}
        onCancel={vi.fn()}
        onDelete={vi.fn()}
        onSelectLanguage={onSelectLanguage}
        onDismissError={vi.fn()}
      />,
    );

    const faActivate = screen.getByRole("button", { name: "Activate fa" });
    expect(faActivate).toBeDisabled();

    const enFaActivate = screen.getByRole("button", { name: "Activate en-fa" });
    expect(enFaActivate).toBeEnabled();
    fireEvent.click(enFaActivate);
    expect(onSelectLanguage).toHaveBeenCalledWith("en-fa", "en");
  });

  it("shows Active button disabled for the currently active pack", () => {
    render(
      <ModelsView
        models={SAMPLE_MODELS}
        progressMap={{}}
        errorsMap={{}}
        onDownload={vi.fn()}
        onCancel={vi.fn()}
        onDelete={vi.fn()}
        onSelectLanguage={vi.fn()}
        onDismissError={vi.fn()}
      />,
    );

    const activeBtn = screen.getByRole("button", { name: "en-fa is active" });
    expect(activeBtn).toBeDisabled();
    expect(activeBtn).toHaveTextContent("Active");
  });

  it("renders friendly error message with retry and dismiss actions", () => {
    const onDownload = vi.fn();
    const onDismissError = vi.fn();
    render(
      <ModelsView
        models={SAMPLE_MODELS}
        progressMap={{}}
        errorsMap={{ fa: "checksum mismatch for `fa`: expected aaa, got bbb" }}
        onDownload={onDownload}
        onCancel={vi.fn()}
        onDelete={vi.fn()}
        onSelectLanguage={vi.fn()}
        onDismissError={onDismissError}
      />,
    );

    expect(screen.getByText(/Download integrity check failed/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Retry fa" }));
    expect(onDownload).toHaveBeenCalledWith("fa");
    fireEvent.click(screen.getByRole("button", { name: /Dismiss error/i }));
    expect(onDismissError).toHaveBeenCalledWith("fa");
  });

  it("requires inline confirmation before deleting an installed model", () => {
    const onDelete = vi.fn();
    render(
      <ModelsView
        models={SAMPLE_MODELS}
        progressMap={{}}
        errorsMap={{}}
        onDownload={vi.fn()}
        onCancel={vi.fn()}
        onDelete={onDelete}
        onSelectLanguage={vi.fn()}
        onDismissError={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Delete en-fa" }));
    expect(onDelete).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Cancel delete en-fa" }));
    expect(onDelete).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Delete en-fa" }));
    fireEvent.click(screen.getByRole("button", { name: "Confirm delete en-fa" }));
    expect(onDelete).toHaveBeenCalledWith("en-fa");
  });

  it("disables Delete and Activate controls while a job is active", () => {
    const models: ModelEntry[] = [
      { ...SAMPLE_MODELS[2], status: "installed", active: false, active_lang_code: null },
    ];
    render(
      <ModelsView
        models={models}
        progressMap={{}}
        errorsMap={{}}
        isJobActive={true}
        onDownload={vi.fn()}
        onCancel={vi.fn()}
        onDelete={vi.fn()}
        onSelectLanguage={vi.fn()}
        onDismissError={vi.fn()}
      />,
    );

    expect(screen.getByRole("button", { name: "Activate en-fa" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Delete en-fa" })).toBeDisabled();
  });
});

const SAMPLE_DEVICES: AudioInputDevice[] = [
  { id: "MacBook Pro Microphone", name: "MacBook Pro Microphone", is_default: true },
  { id: "USB Headset", name: "USB Headset", is_default: false },
];

const DEFAULT_TRANSCRIBE_PROPS = {
  inputMode: "file" as const,
  onChangeInputMode: vi.fn(),
  inputDevices: SAMPLE_DEVICES,
  selectedDeviceId: "MacBook Pro Microphone",
  loadingDevices: false,
  onSelectDevice: vi.fn(),
  onRefreshDevices: vi.fn(),
  liveEvent: null,
  onStartLive: vi.fn(),
  onStopLive: vi.fn(),
};

describe("TranscribeView", () => {
  it("shows model CTA when no model is selected", () => {
    const onGoToModels = vi.fn();
    render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        activeModel={null}
        activeLanguage={null}
        progress={null}
        result={null}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={onGoToModels}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: /Download a model/i }));
    expect(onGoToModels).toHaveBeenCalled();
  });

  it("switches to Microphone mode, selects a device, and starts recording", () => {
    const onChangeInputMode = vi.fn();
    const onSelectDevice = vi.fn();
    const onStartLive = vi.fn();

    const { rerender } = render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[0]}
        onChangeInputMode={onChangeInputMode}
        onSelectDevice={onSelectDevice}
        onStartLive={onStartLive}
        progress={null}
        result={null}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("tab", { name: /Microphone/i }));
    expect(onChangeInputMode).toHaveBeenCalledWith("mic");

    rerender(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        inputMode="mic"
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[0]}
        onChangeInputMode={onChangeInputMode}
        onSelectDevice={onSelectDevice}
        onStartLive={onStartLive}
        progress={null}
        result={null}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    fireEvent.change(screen.getByLabelText("Microphone device"), {
      target: { value: "USB Headset" },
    });
    expect(onSelectDevice).toHaveBeenCalledWith("USB Headset");

    fireEvent.click(screen.getByRole("button", { name: /Start Recording/i }));
    expect(onStartLive).toHaveBeenCalledWith("MacBook Pro Microphone");
  });

  it("renders live listening state with level meter, RTL partials, silence warning, and Stop", () => {
    const onStopLive = vi.fn();
    render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        inputMode="mic"
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[1]}
        liveEvent={{
          stage: "listening",
          committed_text: "سلام دنیا.",
          partial_text: "این تست زنده است",
          level: 0.65,
          duration_secs: 12.4,
          device_name: "MacBook Pro Microphone",
          silence_warning: true,
        }}
        onStopLive={onStopLive}
        progress={null}
        result={null}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    expect(screen.getByText("Listening...")).toBeInTheDocument();
    expect(screen.getByText("00:12")).toBeInTheDocument();
    expect(screen.getByRole("meter", { name: "Microphone input level" })).toHaveAttribute(
      "aria-valuenow",
      "65",
    );
    expect(screen.getByText(/System Settings → Privacy & Security → Microphone/i)).toBeVisible();
    const partial = screen.getByText("این تست زنده است");
    expect(partial.closest("p")).toHaveAttribute("dir", "auto");
    expect(partial).toHaveClass("italic");

    fireEvent.click(screen.getByRole("button", { name: /Stop/i }));
    expect(onStopLive).toHaveBeenCalled();
  });

  it("shows transcribing progress and triggers cancel", () => {
    const onCancel = vi.fn();
    render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[1]}
        progress={{
          stage: "transcribing",
          progress: 0.5,
          position_secs: 5,
          duration_secs: 10,
          file_name: "talk.mp3",
        }}
        result={null}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={onCancel}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    expect(screen.getByText("Transcribing...")).toBeInTheDocument();
    expect(screen.getByText("50%")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Cancel/i }));
    expect(onCancel).toHaveBeenCalled();
  });

  it("toggles timestamps, copies, and saves Persian transcript", async () => {
    const onCopy = vi.fn(async () => {});
    const onSaveTxt = vi.fn(async () => {});
    render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[1]}
        progress={null}
        result={SAMPLE_RESULT}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={onCopy}
        onSaveTxt={onSaveTxt}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    expect(screen.getByText("30.0× RT")).toBeInTheDocument();
    expect(screen.getByText("سلام دنیا. این تست است.")).toHaveAttribute("dir", "auto");

    fireEvent.click(screen.getByRole("button", { name: /Timestamps/i }));
    expect(screen.getByText("[00:00]")).toBeInTheDocument();
    expect(screen.getByText("[00:02]")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /Copy/i }));
    await waitFor(() => {
      expect(onCopy).toHaveBeenCalledWith("[00:00] سلام دنیا.\n[00:02] این تست است.");
    });

    fireEvent.click(screen.getByRole("button", { name: /Save \.txt/i }));
    await waitFor(() => {
      expect(onSaveTxt).toHaveBeenCalledWith(
        "sample.wav",
        "[00:00] سلام دنیا.\n[00:02] این تست است.",
      );
    });
  });

  it("renders error banner with dismiss action", () => {
    const onDismissError = vi.fn();
    render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[0]}
        progress={null}
        result={null}
        error="Unsupported file type."
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={onDismissError}
        onGoToModels={vi.fn()}
      />,
    );

    expect(screen.getByText("Unsupported file type.")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Dismiss error/i }));
    expect(onDismissError).toHaveBeenCalled();
  });
});

describe("SettingsView", () => {
  it("shows storage usage, opens folder, dismisses errors, and updates thread count", () => {
    const onChangeThreads = vi.fn();
    const onOpenModelsDir = vi.fn();
    const onDismissError = vi.fn();
    const state: AppStateSnapshot = {
      platform: "macos",
      settings: {
        models_dir: "/Users/test/Library/Application Support/com.tinyasr.desktop/models",
        threads: 4,
        selected_pack_id: null,
        selected_lang_code: null,
      },
      default_models_dir: "/Users/test/Library/Application Support/com.tinyasr.desktop/models",
      default_threads: 4,
      total_disk_bytes: 34_600_000,
      api_version: 10,
      hf_repo: "TelegramMessenger/TinyASR",
      hf_revision: "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239",
      runtime_commit: "c2e03f26442ab2e4b9e14c3919a85eede2f86d84",
    };

    render(
      <SettingsView
        appState={state}
        onPickModelsDir={vi.fn()}
        onOpenModelsDir={onOpenModelsDir}
        onResetModelsDir={vi.fn()}
        onChangeThreads={onChangeThreads}
        onDismissError={onDismissError}
        saving={false}
        error="Sample settings error"
      />,
    );

    expect(screen.getByText("33.0 MiB used")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Open Folder/i }));
    expect(onOpenModelsDir).toHaveBeenCalled();
    fireEvent.change(screen.getByLabelText("CPU threads"), { target: { value: "6" } });
    expect(onChangeThreads).toHaveBeenCalledWith(6);
    fireEvent.click(screen.getByRole("button", { name: /Dismiss error/i }));
    expect(onDismissError).toHaveBeenCalled();
  });

  it("disables storage and thread controls while a job is active", () => {
    const state: AppStateSnapshot = {
      platform: "macos",
      settings: {
        models_dir: "/Users/test/models",
        threads: 4,
        selected_pack_id: null,
        selected_lang_code: null,
      },
      default_models_dir: "/Users/test/models",
      default_threads: 4,
      total_disk_bytes: 0,
      api_version: 10,
      hf_repo: "TelegramMessenger/TinyASR",
      hf_revision: "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239",
      runtime_commit: "c2e03f26442ab2e4b9e14c3919a85eede2f86d84",
    };

    render(
      <SettingsView
        appState={state}
        isJobActive={true}
        onPickModelsDir={vi.fn()}
        onOpenModelsDir={vi.fn()}
        onResetModelsDir={vi.fn()}
        onChangeThreads={vi.fn()}
        onDismissError={vi.fn()}
        saving={false}
        error={null}
      />,
    );

    expect(screen.getByRole("button", { name: /Choose Folder/i })).toBeDisabled();
    expect(screen.getByLabelText("CPU threads")).toBeDisabled();
    expect(
      screen.getByText(/Stop the active transcription or recording to change/i),
    ).toBeInTheDocument();
  });

  it("hides desktop folder actions on Android while keeping storage and thread controls", () => {
    const state: AppStateSnapshot = {
      platform: "android",
      settings: {
        models_dir: "/data/user/0/com.tinyasr.desktop/files/models",
        threads: 4,
        selected_pack_id: null,
        selected_lang_code: null,
      },
      default_models_dir: "/data/user/0/com.tinyasr.desktop/files/models",
      default_threads: 4,
      total_disk_bytes: 34_600_000,
      api_version: 10,
      hf_repo: "TelegramMessenger/TinyASR",
      hf_revision: "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239",
      runtime_commit: "c2e03f26442ab2e4b9e14c3919a85eede2f86d84",
    };

    render(
      <SettingsView
        appState={state}
        onPickModelsDir={vi.fn()}
        onOpenModelsDir={vi.fn()}
        onResetModelsDir={vi.fn()}
        onChangeThreads={vi.fn()}
        onDismissError={vi.fn()}
        saving={false}
        error={null}
      />,
    );

    expect(screen.queryByRole("button", { name: /Choose Folder/i })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Open Folder/i })).not.toBeInTheDocument();
    expect(screen.getByText("33.0 MiB used")).toBeInTheDocument();
    expect(screen.getByLabelText("CPU threads")).toBeEnabled();
    expect(screen.getByText(/private app storage/i)).toBeInTheDocument();
  });
});

describe("TranscribeView Android copy", () => {
  it("uses Android copy without drag-and-drop framing and shows Android mic permission guidance", () => {
    const { rerender } = render(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        platform="android"
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[0]}
        progress={null}
        result={null}
        error={null}
        isDragOver={true}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    expect(screen.getByText("Transcribe an audio file")).toBeInTheDocument();
    expect(screen.queryByText(/Drop an audio file/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/your Mac/i)).not.toBeInTheDocument();

    rerender(
      <TranscribeView
        {...DEFAULT_TRANSCRIBE_PROPS}
        platform="android"
        inputMode="mic"
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[1]}
        liveEvent={{
          stage: "listening",
          committed_text: "سلام",
          partial_text: "",
          level: 0.0,
          duration_secs: 4.0,
          device_name: "Default Microphone",
          silence_warning: true,
        }}
        progress={null}
        result={null}
        error={null}
        isDragOver={false}
        onPickFile={vi.fn()}
        onCancel={vi.fn()}
        onCopy={vi.fn(async () => {})}
        onSaveTxt={vi.fn(async () => {})}
        onClear={vi.fn()}
        onDismissError={vi.fn()}
        onGoToModels={vi.fn()}
      />,
    );

    expect(
      screen.getByText(/Android Settings → Apps → TinyASR → Permissions → Microphone/i),
    ).toBeVisible();
    expect(screen.queryByText(/System Settings/i)).not.toBeInTheDocument();
  });
});

describe("Sidebar", () => {
  it("shows active job indicator in both desktop sidebar and mobile bottom nav", () => {
    const { rerender } = render(
      <Sidebar
        activeTab="models"
        onSelectTab={vi.fn()}
        activePackId="en-fa"
        activeLanguage={{ code: "fa", name: "Persian", native_name: "فارسی" }}
        installedCount={1}
        isJobActive={false}
      />,
    );

    expect(screen.queryAllByLabelText("Transcription active")).toHaveLength(0);
    expect(screen.getByRole("navigation", { name: "Main navigation" })).toBeInTheDocument();
    expect(screen.getByRole("navigation", { name: "Mobile navigation" })).toBeInTheDocument();

    rerender(
      <Sidebar
        activeTab="models"
        onSelectTab={vi.fn()}
        activePackId="en-fa"
        activeLanguage={{ code: "fa", name: "Persian", native_name: "فارسی" }}
        installedCount={1}
        isJobActive={true}
      />,
    );

    expect(screen.getAllByLabelText("Transcription active")).toHaveLength(2);
  });
});
