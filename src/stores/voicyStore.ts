import { create } from "zustand";
import { commands, type VoicyConfig } from "@/bindings";

/** Voicy's own preferences (voicy.json), shared by every page so a change
 *  such as Focus mode shows up everywhere at once. */
interface VoicyStore {
  config: VoicyConfig | null;
  load: () => Promise<void>;
  update: (patch: Partial<VoicyConfig>) => Promise<void>;
}

export const useVoicyStore = create<VoicyStore>((set, get) => ({
  config: null,
  load: async () => {
    try {
      set({ config: await commands.voicyGetConfig() });
    } catch (e) {
      console.error(e);
    }
  },
  update: async (patch) => {
    const before = get().config;
    if (!before) return;
    const next = { ...before, ...patch };
    set({ config: next });
    const res = await commands.voicySetConfig(next);
    if (res.status === "error") {
      console.error(res.error);
      set({ config: before });
    }
  },
}));

/** Focus mode and each of its parts, resolved (a part only counts when Focus
 *  mode is on). */
export function useFocus() {
  const config = useVoicyStore((s) => s.config);
  const on = config?.focus_mode ?? false;
  return {
    on,
    calmMotion: on && (config?.focus_calm_motion ?? true),
    shortSettings: on && (config?.focus_short_settings ?? true),
  };
}
