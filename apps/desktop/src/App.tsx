import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Sidebar } from "./components/Sidebar";
import {
  cancelDownload,
  cancelTranscription,
  deleteModel,
  downloadModel,
  ensureAndroidMicPermission,
  getAppState,
  listInputDevices,
  listModels,
  onDownloadProgress,
  onLiveTranscriptionEvent,
  onNativeFileDrop,
  onTranscriptionProgress,
  openModelsFolder,
  pickAudioFile,
  pickModelsDirectory,
  resolveAudioInput,
  saveTranscriptTxt,
  selectModelLanguage,
  startLiveTranscription,
  stopLiveTranscription,
  transcribeFile,
  updateSettings,
} from "./lib/api";
import { isSupportedAudioFile } from "./lib/format";
import type {
  AppStateSnapshot,
  AudioInputDevice,
  DownloadProgress,
  LiveTranscriptEvent,
  ModelEntry,
  NavTab,
  TranscribeInputMode,
  TranscriptResult,
  TranscriptionProgress,
} from "./lib/types";
import { ModelsView } from "./views/ModelsView";
import { SettingsView } from "./views/SettingsView";
import { TranscribeView } from "./views/TranscribeView";

export function App() {
  const [activeTab, setActiveTab] = useState<NavTab>("models");
  const hasInitializedTab = useRef(false);

  const [appState, setAppState] = useState<AppStateSnapshot | null>(null);
  const [models, setModels] = useState<ModelEntry[]>([]);
  const [progressMap, setProgressMap] = useState<Record<string, DownloadProgress>>({});
  const [errorsMap, setErrorsMap] = useState<Record<string, string>>({});
  const [settingsError, setSettingsError] = useState<string | null>(null);
  const [savingSettings, setSavingSettings] = useState(false);
  const [loadingInitial, setLoadingInitial] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [inputMode, setInputMode] = useState<TranscribeInputMode>("file");
  const [inputDevices, setInputDevices] = useState<AudioInputDevice[]>([]);
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const [loadingDevices, setLoadingDevices] = useState(false);

  const [txProgress, setTxProgress] = useState<TranscriptionProgress | null>(null);
  const [liveEvent, setLiveEvent] = useState<LiveTranscriptEvent | null>(null);
  const [txResult, setTxResult] = useState<TranscriptResult | null>(null);
  const [txError, setTxError] = useState<string | null>(null);
  const [isDragOver, setIsDragOver] = useState(false);
  const tempInputCleanupRef = useRef<(() => void) | null>(null);

  const runTempInputCleanup = useCallback(() => {
    const fn = tempInputCleanupRef.current;
    tempInputCleanupRef.current = null;
    fn?.();
  }, []);

  const refreshAll = useCallback(async () => {
    const [nextState, nextModels] = await Promise.all([getAppState(), listModels()]);
    setAppState(nextState);
    setModels(nextModels);
    if (!hasInitializedTab.current) {
      hasInitializedTab.current = true;
      const anyInstalled = nextModels.some((m) => m.kind === "asr" && m.status === "installed");
      setActiveTab(anyInstalled ? "transcribe" : "models");
    }
  }, []);

  const refreshInputDevices = useCallback(async () => {
    setLoadingDevices(true);
    try {
      const devices = await listInputDevices();
      setInputDevices(devices);
      setSelectedDeviceId((prev) => {
        if (prev && devices.some((d) => d.id === prev)) {
          return prev;
        }
        return devices.find((d) => d.is_default)?.id ?? devices[0]?.id ?? null;
      });
    } catch (err) {
      setTxError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoadingDevices(false);
    }
  }, []);

  useEffect(() => {
    refreshAll()
      .catch((err) => {
        setLoadError(err instanceof Error ? err.message : String(err));
      })
      .finally(() => {
        setLoadingInitial(false);
      });
  }, [refreshAll]);

  useEffect(() => {
    if (activeTab === "transcribe") {
      refreshInputDevices().catch(() => {});
    }
  }, [activeTab, refreshInputDevices]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    onDownloadProgress((progress) => {
      setProgressMap((prev) => ({ ...prev, [progress.pack_id]: progress }));
      if (progress.stage === "error") {
        setErrorsMap((prev) => ({
          ...prev,
          [progress.pack_id]: progress.message ?? "Download failed",
        }));
        refreshAll().catch(() => {});
      } else if (progress.stage === "completed" || progress.stage === "cancelled") {
        refreshAll().catch(() => {});
        setProgressMap((prev) => {
          const next = { ...prev };
          delete next[progress.pack_id];
          return next;
        });
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [refreshAll]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    onTranscriptionProgress((progress) => {
      if (progress.stage === "completed" && progress.result) {
        runTempInputCleanup();
        setTxProgress(null);
        setTxResult(progress.result);
        setTxError(null);
      } else if (progress.stage === "cancelled") {
        runTempInputCleanup();
        setTxProgress(null);
      } else if (progress.stage === "error") {
        runTempInputCleanup();
        setTxProgress(null);
        setTxError(progress.message ?? "Transcription failed.");
      } else {
        setTxProgress(progress);
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [runTempInputCleanup]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    onLiveTranscriptionEvent((event) => {
      if (event.stage === "completed" && event.result) {
        setLiveEvent(null);
        setTxResult(event.result);
        setTxError(null);
      } else if (event.stage === "error") {
        setLiveEvent(null);
        setTxError(event.message ?? "Microphone recording failed.");
      } else {
        setLiveEvent(event);
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  const startTranscription = useCallback(
    async (filePath: string) => {
      if (!filePath.startsWith("content://") && !isSupportedAudioFile(filePath)) {
        setTxError(
          "Unsupported file type. Drop or choose a WAV, MP3, M4A, AAC, OGG, or FLAC audio file.",
        );
        return;
      }
      setActiveTab("transcribe");
      setInputMode("file");
      setTxError(null);
      setTxResult(null);
      setLiveEvent(null);
      runTempInputCleanup();
      try {
        const resolved = resolveAudioInput(filePath);
        tempInputCleanupRef.current = resolved.cleanup;
        await transcribeFile(resolved.path);
      } catch (err) {
        runTempInputCleanup();
        setTxProgress(null);
        setTxError(err instanceof Error ? err.message : String(err));
      }
    },
    [runTempInputCleanup],
  );

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    onNativeFileDrop({
      onEnter: () => setIsDragOver(true),
      onLeave: () => setIsDragOver(false),
      onDrop: (paths) => {
        const first = paths[0];
        if (first) {
          startTranscription(first).catch(() => {});
        }
      },
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [startTranscription]);

  const activeModel = useMemo(() => models.find((m) => m.active) ?? null, [models]);
  const activeLanguage = useMemo(() => {
    if (!activeModel || !activeModel.active_lang_code) {
      return null;
    }
    return activeModel.languages.find((l) => l.code === activeModel.active_lang_code) ?? null;
  }, [activeModel]);
  const installedCount = useMemo(
    () => models.filter((m) => m.kind === "asr" && m.status === "installed").length,
    [models],
  );

  const handleDownload = useCallback(
    async (packId: string) => {
      setErrorsMap((prev) => {
        const next = { ...prev };
        delete next[packId];
        return next;
      });
      setModels((prev) => prev.map((m) => (m.id === packId ? { ...m, status: "downloading" } : m)));
      try {
        await downloadModel(packId);
      } catch (err) {
        setErrorsMap((prev) => ({
          ...prev,
          [packId]: err instanceof Error ? err.message : String(err),
        }));
        await refreshAll();
      }
    },
    [refreshAll],
  );

  const handleCancel = useCallback(async (packId: string) => {
    try {
      await cancelDownload(packId);
    } catch {
      // Event stream / refresh reconciles final state.
    }
  }, []);

  const handleDelete = useCallback(async (packId: string) => {
    try {
      const nextState = await deleteModel(packId);
      setAppState(nextState);
      const nextModels = await listModels();
      setModels(nextModels);
    } catch (err) {
      setErrorsMap((prev) => ({
        ...prev,
        [packId]: err instanceof Error ? err.message : String(err),
      }));
    }
  }, []);

  const handleSelectLanguage = useCallback(async (packId: string, langCode: string) => {
    try {
      const nextState = await selectModelLanguage(packId, langCode);
      setAppState(nextState);
      const nextModels = await listModels();
      setModels(nextModels);
    } catch (err) {
      setErrorsMap((prev) => ({
        ...prev,
        [packId]: err instanceof Error ? err.message : String(err),
      }));
    }
  }, []);

  const handlePickAudio = useCallback(async () => {
    const selected = await pickAudioFile();
    if (selected) {
      await startTranscription(selected);
    }
  }, [startTranscription]);

  const handleCancelTranscription = useCallback(async () => {
    try {
      await cancelTranscription();
    } catch {
      setTxProgress(null);
    }
  }, []);

  const handleStartLive = useCallback(async (deviceId: string | null) => {
    setTxError(null);
    setTxResult(null);
    setTxProgress(null);
    try {
      const granted = await ensureAndroidMicPermission();
      if (!granted) {
        setTxError(
          "Microphone permission denied. Allow access in Android Settings → Apps → TinyASR → Permissions → Microphone.",
        );
        return;
      }
      await startLiveTranscription(deviceId);
    } catch (err) {
      setLiveEvent(null);
      setTxError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  const handleStopLive = useCallback(async () => {
    try {
      await stopLiveTranscription();
    } catch (err) {
      setLiveEvent(null);
      setTxError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  const handleCopyTranscript = useCallback(async (content: string) => {
    await navigator.clipboard.writeText(content);
  }, []);

  const handleSaveTranscript = useCallback(async (fileName: string, content: string) => {
    try {
      await saveTranscriptTxt(fileName, content);
    } catch (err) {
      setTxError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  const handlePickModelsDir = useCallback(async () => {
    if (!appState) {
      return;
    }
    setSettingsError(null);
    const chosen = await pickModelsDirectory(appState.settings.models_dir);
    if (!chosen) {
      return;
    }
    setSavingSettings(true);
    try {
      const nextState = await updateSettings({ models_dir: chosen });
      setAppState(nextState);
      setModels(await listModels());
    } catch (err) {
      setSettingsError(err instanceof Error ? err.message : String(err));
    } finally {
      setSavingSettings(false);
    }
  }, [appState]);

  const handleResetModelsDir = useCallback(async () => {
    setSettingsError(null);
    setSavingSettings(true);
    try {
      const nextState = await updateSettings({ reset_models_dir: true });
      setAppState(nextState);
      setModels(await listModels());
    } catch (err) {
      setSettingsError(err instanceof Error ? err.message : String(err));
    } finally {
      setSavingSettings(false);
    }
  }, []);

  const handleChangeThreads = useCallback(async (threads: number) => {
    setSettingsError(null);
    setSavingSettings(true);
    try {
      const nextState = await updateSettings({ threads });
      setAppState(nextState);
    } catch (err) {
      setSettingsError(err instanceof Error ? err.message : String(err));
    } finally {
      setSavingSettings(false);
    }
  }, []);

  const handleOpenModelsDir = useCallback(async () => {
    setSettingsError(null);
    try {
      await openModelsFolder();
    } catch (err) {
      setSettingsError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  const isJobActive = txProgress !== null || liveEvent !== null;

  if (loadError) {
    return (
      <div className="flex h-full items-center justify-center p-8 text-center">
        <div className="max-w-md rounded-xl border border-danger/30 bg-panel p-6">
          <h1 className="text-base font-semibold text-ink">Failed to load TinyASR</h1>
          <p className="mt-2 text-xs text-danger">{loadError}</p>
        </div>
      </div>
    );
  }

  if (loadingInitial && !appState) {
    return (
      <div className="flex h-full items-center justify-center bg-surface text-ink">
        <div className="flex flex-col items-center gap-3 text-center">
          <div className="h-6 w-6 animate-spin rounded-full border-2 border-border border-t-accent" />
          <p className="text-xs text-ink-muted">Loading TinyASR…</p>
        </div>
      </div>
    );
  }

  return (
    <div className="flex h-full w-full flex-col-reverse overflow-hidden bg-surface text-ink pt-[env(safe-area-inset-top)] md:flex-row md:pt-0">
      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        activePackId={activeModel?.id ?? null}
        activeLanguage={activeLanguage}
        installedCount={installedCount}
        isJobActive={isJobActive}
      />

      <main className="min-h-0 min-w-0 flex-1 overflow-hidden">
        {activeTab === "transcribe" ? (
          <TranscribeView
            platform={appState?.platform}
            activeModel={activeModel}
            activeLanguage={activeLanguage}
            inputMode={inputMode}
            onChangeInputMode={setInputMode}
            inputDevices={inputDevices}
            selectedDeviceId={selectedDeviceId}
            loadingDevices={loadingDevices}
            onSelectDevice={setSelectedDeviceId}
            onRefreshDevices={() => {
              refreshInputDevices().catch(() => {});
            }}
            progress={txProgress}
            liveEvent={liveEvent}
            result={txResult}
            error={txError}
            isDragOver={isDragOver}
            onPickFile={handlePickAudio}
            onStartLive={handleStartLive}
            onStopLive={handleStopLive}
            onCancel={handleCancelTranscription}
            onCopy={handleCopyTranscript}
            onSaveTxt={handleSaveTranscript}
            onClear={() => {
              setTxResult(null);
              setTxError(null);
              setLiveEvent(null);
            }}
            onDismissError={() => setTxError(null)}
            onGoToModels={() => setActiveTab("models")}
          />
        ) : null}

        {activeTab === "models" ? (
          <ModelsView
            models={models}
            progressMap={progressMap}
            errorsMap={errorsMap}
            isJobActive={isJobActive}
            onDownload={handleDownload}
            onCancel={handleCancel}
            onDelete={handleDelete}
            onSelectLanguage={handleSelectLanguage}
            onDismissError={(packId) =>
              setErrorsMap((prev) => {
                const next = { ...prev };
                delete next[packId];
                return next;
              })
            }
          />
        ) : null}

        {activeTab === "settings" && appState ? (
          <SettingsView
            appState={appState}
            isJobActive={isJobActive}
            onPickModelsDir={handlePickModelsDir}
            onOpenModelsDir={handleOpenModelsDir}
            onResetModelsDir={handleResetModelsDir}
            onChangeThreads={handleChangeThreads}
            onDismissError={() => setSettingsError(null)}
            saving={savingSettings}
            error={settingsError}
          />
        ) : null}
      </main>
    </div>
  );
}

export default App;
