import { create } from 'zustand';
import type { AppView } from '../registry/toolRegistry';

interface NavState {
  activeView: AppView;
  setActiveView: (view: AppView) => void;
  openLauncher: () => void;
  openCleaner: () => void;
  openAiDoctor: () => void;
}

export const useNavStore = create<NavState>((set) => ({
  activeView: 'launcher',
  setActiveView: (view) => set({ activeView: view }),
  openLauncher: () => set({ activeView: 'launcher' }),
  openCleaner: () => set({ activeView: 'cleaner' }),
  openAiDoctor: () => set({ activeView: 'ai-doctor' }),
}));
