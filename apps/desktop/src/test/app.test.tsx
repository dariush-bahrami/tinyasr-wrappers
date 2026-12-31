import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { filterModels, formatBytes, formatStageLabel } from "../lib/format";
import type { AppStateSnapshot, ModelEntry } from "../lib/types";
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

describe("format helpers", () => {
  it("formats byte sizes cleanly", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1024 * 1024)).toBe("1.0 MiB");
    expect(formatBytes(35_815_690)).toBe("34.2 MiB");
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
    const onDownload = vi.fn();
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
        onDownload={onDownload}
        onCancel={onCancel}
        onDelete={vi.fn()}
        onSelectLanguage={onSelectLanguage}
        onDismissError={vi.fn()}
      />,
    );

    expect(screen.getByText("Verifying checksum...")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Cancel/i })).toBeInTheDocument();

    const enButton = screen.getByRole("button", { name: /English\s+en/i });
    fireEvent.click(enButton);
    expect(onSelectLanguage).toHaveBeenCalledWith("en-fa", "en");

    fireEvent.click(screen.getByRole("button", { name: /Cancel/i }));
    expect(onCancel).toHaveBeenCalledWith("fa");
  });

  it("renders friendly error message with dismiss action", () => {
    const onDismissError = vi.fn();
    render(
      <ModelsView
        models={SAMPLE_MODELS}
        progressMap={{}}
        errorsMap={{ fa: "checksum mismatch for `fa`: expected aaa, got bbb" }}
        onDownload={vi.fn()}
        onCancel={vi.fn()}
        onDelete={vi.fn()}
        onSelectLanguage={vi.fn()}
        onDismissError={onDismissError}
      />,
    );

    expect(screen.getByText(/Download integrity check failed/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Dismiss error/i }));
    expect(onDismissError).toHaveBeenCalledWith("fa");
  });
});

describe("TranscribeView", () => {
  it("shows empty CTA when no model is selected", () => {
    const onGoToModels = vi.fn();
    render(<TranscribeView activeModel={null} activeLanguage={null} onGoToModels={onGoToModels} />);

    fireEvent.click(screen.getByRole("button", { name: /Download a model/i }));
    expect(onGoToModels).toHaveBeenCalled();
  });

  it("displays active pack and Persian native label when selected", () => {
    render(
      <TranscribeView
        activeModel={SAMPLE_MODELS[2]}
        activeLanguage={SAMPLE_MODELS[2].languages[1]}
        onGoToModels={vi.fn()}
      />,
    );

    expect(screen.getByText(/Ready for Phase 3/i)).toBeInTheDocument();
    expect(screen.getAllByText("فارسی").length).toBeGreaterThan(0);
  });
});

describe("SettingsView", () => {
  it("shows storage usage and updates thread count", () => {
    const onChangeThreads = vi.fn();
    const state: AppStateSnapshot = {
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
        onResetModelsDir={vi.fn()}
        onChangeThreads={onChangeThreads}
        saving={false}
        error={null}
      />,
    );

    expect(screen.getByText("33.0 MiB used")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("CPU threads"), { target: { value: "6" } });
    expect(onChangeThreads).toHaveBeenCalledWith(6);
  });
});
