import { useCallback, useEffect, useMemo, useState } from "react";
import { Sidebar } from "./components/Sidebar";
import {
  cancelDownload,
  deleteModel,
  downloadModel,
  getAppState,
  listModels,
  onDownloadProgress,
  pickModelsDirectory,
  selectModelLanguage,
  updateSettings,
} from "./lib/api";
import type { AppStateSnapshot, DownloadProgress, ModelEntry, NavTab } from "./lib/types";
import { ModelsView } from "./views/ModelsView";
import { SettingsView } from "./views/SettingsView";
import { TranscribeView } from "./views/TranscribeView";

export function App() {
  const [activeTab, setActiveTab] = useState<NavTab>("models");
  const [appState, setAppState] = useState<AppStateSnapshot | null>(null);
  const [models, setModels] = useState<ModelEntry[]>([]);
  const [progressMap, setProgressMap] = useState<Record<string, DownloadProgress>>({});
  const [errorsMap, setErrorsMap] = useState<Record<string, string>>({});
  const [settingsError, setSettingsError] = useState<string | null>(null);
  const [savingSettings, setSavingSettings] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);

  const refreshAll = useCallback(async () => {
    const [nextState, nextModels] = await Promise.all([getAppState(), listModels()]);
    setAppState(nextState);
    setModels(nextModels);
  }, []);

  useEffect(() => {
    refreshAll().catch((err) => {
      setLoadError(err instanceof Error ? err.message : String(err));
    });
  }, [refreshAll]);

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

  return (
    <div className="flex h-full w-full overflow-hidden bg-surface text-ink">
      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        activePackId={activeModel?.id ?? null}
        activeLanguage={activeLanguage}
        installedCount={installedCount}
      />

      <main className="min-w-0 flex-1 overflow-hidden">
        {activeTab === "transcribe" ? (
          <TranscribeView
            activeModel={activeModel}
            activeLanguage={activeLanguage}
            onGoToModels={() => setActiveTab("models")}
          />
        ) : null}

        {activeTab === "models" ? (
          <ModelsView
            models={models}
            progressMap={progressMap}
            errorsMap={errorsMap}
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
            onPickModelsDir={handlePickModelsDir}
            onResetModelsDir={handleResetModelsDir}
            onChangeThreads={handleChangeThreads}
            saving={savingSettings}
            error={settingsError}
          />
        ) : null}
      </main>
    </div>
  );
}

export default App;
