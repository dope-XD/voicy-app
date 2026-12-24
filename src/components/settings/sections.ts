/** The sections of the Settings page, in the order of their tabs. */
export const SETTINGS_SECTIONS = [
  { id: "general", label: "settings.page.general" },
  { id: "models", label: "sidebar.models" },
  { id: "advanced", label: "sidebar.advanced" },
  { id: "postprocessing", label: "sidebar.postProcessing" },
  { id: "debug", label: "sidebar.debug" },
  { id: "about", label: "sidebar.about" },
] as const;

export type SettingsSection = (typeof SETTINGS_SECTIONS)[number]["id"];

const IDS: ReadonlySet<string> = new Set(SETTINGS_SECTIONS.map((s) => s.id));

export const isSettingsSection = (id: string): id is SettingsSection =>
  IDS.has(id);
