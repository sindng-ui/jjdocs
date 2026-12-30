import React, { useEffect } from 'react';
import { AppTopBar } from './modules/launcher/AppTopBar';
import { LauncherHome } from './modules/launcher/LauncherHome';
import { CleanerWorkspace } from './modules/cleaner/CleanerWorkspace';
import { AiDoctorWorkspace } from './modules/ai-doctor/AiDoctorWorkspace';
import { useNavStore } from './store/useNavStore';
import { useCleanerStore } from './store/useCleanerStore';
import { useAiDoctorStore } from './store/useAiDoctorStore';
import { tauriApi } from './utils/tauriApi';

export const App: React.FC = () => {
  const activeView = useNavStore((s) => s.activeView);
  const setSystemStatus = useCleanerStore((s) => s.setSystemStatus);
  const setWorkspaceDir = useAiDoctorStore((s) => s.setWorkspaceDir);

  useEffect(() => {
    tauriApi
      .getSystemStatus()
      .then((status) => {
        setSystemStatus(status);
        if (
          !useAiDoctorStore.getState().workspaceDir &&
          status.defaultWorkspaceRoots.length > 0
        ) {
          setWorkspaceDir(status.defaultWorkspaceRoots[0]);
        }
      })
      .catch(() => {
        // Allow browser preview without Tauri runtime
      });
  }, [setSystemStatus, setWorkspaceDir]);

  return (
    <div className="flex h-screen flex-col bg-canvas text-slate-100">
      <AppTopBar />
      {activeView === 'launcher' && <LauncherHome />}
      {activeView === 'cleaner' && <CleanerWorkspace />}
      {activeView === 'ai-doctor' && <AiDoctorWorkspace />}
    </div>
  );
};

export default App;
