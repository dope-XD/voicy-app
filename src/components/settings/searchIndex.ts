import type { SidebarSection } from "../Sidebar";

/** What has to be true for a setting to be on its page. */
type When = "linux" | "macos" | "experimental" | "debug";

interface SearchEntry {
  section: SidebarSection;
  /** The row's own title, which is also how the row is found on the page. */
  title: string;
  /** More text to match on. */
  hint?: string;
  when?: When;
}

const shortcut = (id: string): SearchEntry => ({
  section: "general",
  title: `settings.general.shortcut.bindings.${id}.name`,
  hint: `settings.general.shortcut.bindings.${id}.description`,
});
const at =
  (section: SidebarSection, when?: When) =>
  (base: string, name: "title" | "label" = "title"): SearchEntry => ({
    section,
    title: `${base}.${name}`,
    hint: `${base}.description`,
    when,
  });
const general = at("general");
const advanced = at("advanced");
const lab = at("advanced", "experimental");
const debug = at("debug", "debug");
const about = at("about");
const style = (key: string): SearchEntry => ({
  section: "style",
  title: `voicy.style.${key}`,
  hint: `voicy.style.${key}Hint`,
});

/** Every setting the search on the Settings page can find. */
export const SEARCH_INDEX: SearchEntry[] = [
  shortcut("transcribe"),
  shortcut("hands_free"),
  shortcut("command_mode"),
  shortcut("paste_last"),
  general("settings.general.shortcutActivation"),
  shortcut("cancel"),
  general("settings.general.preferredLanguages"),
  general("settings.hindiScript"),
  general("settings.sound.microphone"),
  general("settings.sound.channel"),
  general("settings.debug.muteWhileRecording", "label"),
  general("settings.sound.audioFeedback", "label"),
  general("settings.sound.outputDevice"),
  general("settings.sound.volume"),

  { section: "models", title: "settings.models.title" },

  advanced("settings.advanced.startHidden", "label"),
  advanced("settings.advanced.autostart", "label"),
  advanced("settings.advanced.showTrayIcon", "label"),
  advanced("settings.advanced.overlay.style"),
  advanced("settings.advanced.overlay.position"),
  advanced("settings.advanced.modelUnload"),
  advanced("settings.advanced.experimentalToggle", "label"),
  advanced("settings.advanced.pasteMethod"),
  at("advanced", "linux")("settings.advanced.typingTool"),
  advanced("settings.advanced.clipboardHandling"),
  advanced("settings.advanced.autoSubmit"),
  advanced("settings.advanced.voiceActivityDetection"),
  advanced("settings.advanced.longFormChunking"),
  advanced("settings.advanced.fillerWordRemoval"),
  advanced("settings.advanced.customWords"),
  advanced("settings.debug.appendTrailingSpace", "label"),
  advanced("settings.debug.historyLimit"),
  advanced("settings.debug.recordingRetention"),
  lab("settings.debug.postProcessingToggle", "label"),
  lab("settings.debug.keyboardImplementation"),
  lab("settings.advanced.acceleration.transcribe"),
  lab("settings.advanced.lazyStreamClose", "label"),
  at("advanced", "macos")("settings.advanced.airpodsMode", "label"),
  lab("settings.advanced.vadBackend"),
  lab("settings.advanced.languageDetection"),

  about("appLanguage"),
  about("theme"),
  about("settings.about.version"),
  about("settings.about.appDataDirectory"),
  about("settings.debug.logDirectory"),
  about("settings.about.sourceCode"),
  about("settings.about.licences"),
  about("settings.about.licences"),

  debug("settings.debug.logLevel"),
  debug("settings.debug.onboardingPreview"),
  debug("settings.debug.soundTheme", "label"),
  debug("settings.debug.wordCorrectionThreshold"),
  debug("settings.debug.pasteDelay"),
  debug("settings.debug.pasteDelayAfter"),
  debug("settings.debug.reliablePaste"),
  debug("settings.debug.holdThreshold"),
  debug("settings.debug.recordingBuffer"),
  debug("settings.debug.languageDetectionWindow"),
  debug("settings.debug.alwaysOnMicrophone", "label"),
  debug("settings.debug.keyboardDiagnostic"),
  debug("settings.debug.liveLogs"),

  style("smartCleanup"),
  style("fillers"),
  style("voiceCommands"),
  style("whisperBoost"),
  style("voiceFocus"),
  style("contextNames"),
  style("format.layout"),
  { section: "style", title: "voicy.style.byApp" },
  { section: "style", title: "voicy.style.focus.use" },
  { section: "style", title: "voicy.style.ai.cleanupModel" },
  { section: "style", title: "voicy.style.ai.commandModel" },
  { section: "learning", title: "voicy.learning.fromCorrections" },
  { section: "learning", title: "voicy.learning.habits" },
  { section: "learning", title: "voicy.learning.reset" },
];
