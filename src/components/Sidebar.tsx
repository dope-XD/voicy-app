import React from "react";
import { useTranslation } from "react-i18next";
import {
  Bug,
  Clock3,
  House,
  Info,
  SlidersHorizontal,
  Wand2,
  Wrench,
  AudioLines,
  BookA,
  GraduationCap,
  NotebookPen,
  Type,
  type LucideIcon,
} from "lucide-react";
import { VoicyWordmark } from "./brand/VoicyWordmark";
import { useSettings } from "../hooks/useSettings";
import { useOsType } from "../hooks/useOsType";
import { keycapLabels } from "@/lib/utils/keyboard";
import {
  GeneralSettings,
  AdvancedSettings,
  HistorySettings,
  AboutSettings,
  PostProcessingSettings,
  ModelsSettings,
} from "./settings";
import { HomePage } from "./home/HomePage";
import { DictionaryPage } from "./voicy/DictionaryPage";
import { StylePage } from "./voicy/StylePage";
import { LearningPage } from "./voicy/LearningPage";
import { NotesPage } from "./voicy/NotesPage";
import { Switch } from "./ui/Switch";
import { useFocus, useVoicyStore } from "@/stores/voicyStore";

/** Pages Focus mode tucks behind "More settings": the ones people rarely
 *  change once Voicy is set up. */
const RARELY_CHANGED: ReadonlySet<string> = new Set([
  "models",
  "advanced",
  "postprocessing",
  "debug",
  "about",
]);

export type SidebarSection = keyof typeof SECTIONS_CONFIG;

interface SectionConfig {
  labelKey: string;
  icon: LucideIcon;
  /** `null` when App renders the section itself (Debug, with its handlers). */
  component: React.ComponentType | null;
  enabled: (settings: any) => boolean;
}

export const SECTIONS_CONFIG = {
  home: {
    labelKey: "sidebar.home",
    icon: House,
    component: HomePage,
    enabled: () => true,
  },
  history: {
    labelKey: "sidebar.history",
    icon: Clock3,
    component: HistorySettings,
    enabled: () => true,
  },
  notes: {
    labelKey: "sidebar.notes",
    icon: NotebookPen,
    component: NotesPage,
    enabled: () => true,
  },
  dictionary: {
    labelKey: "sidebar.dictionary",
    icon: BookA,
    component: DictionaryPage,
    enabled: () => true,
  },
  style: {
    labelKey: "sidebar.style",
    icon: Type,
    component: StylePage,
    enabled: () => true,
  },
  learning: {
    labelKey: "sidebar.learning",
    icon: GraduationCap,
    component: LearningPage,
    enabled: () => true,
  },
  models: {
    labelKey: "sidebar.models",
    icon: AudioLines,
    component: ModelsSettings,
    enabled: () => true,
  },
  general: {
    labelKey: "sidebar.general",
    icon: SlidersHorizontal,
    component: GeneralSettings,
    enabled: () => true,
  },
  advanced: {
    labelKey: "sidebar.advanced",
    icon: Wrench,
    component: AdvancedSettings,
    enabled: () => true,
  },
  postprocessing: {
    labelKey: "sidebar.postProcessing",
    icon: Wand2,
    component: PostProcessingSettings,
    enabled: (settings) => settings?.post_process_enabled ?? false,
  },
  debug: {
    labelKey: "sidebar.debug",
    icon: Bug,
    component: null,
    enabled: (settings) => settings?.debug_mode ?? false,
  },
  about: {
    labelKey: "sidebar.about",
    icon: Info,
    component: AboutSettings,
    enabled: () => true,
  },
} as const satisfies Record<string, SectionConfig>;

/** Row height + gap; the selection pill moves in these steps. */
const ROW = 32;
const GAP = 2;

interface SidebarProps {
  activeSection: SidebarSection;
  onSectionChange: (section: SidebarSection) => void;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeSection,
  onSectionChange,
}) => {
  const { t } = useTranslation();
  const { settings } = useSettings();
  const osType = useOsType();

  const focus = useFocus();
  const updateVoicy = useVoicyStore((s) => s.update);
  const focusReady = useVoicyStore((s) => s.config !== null);
  const [showMore, setShowMore] = React.useState(false);

  const all = Object.entries(SECTIONS_CONFIG)
    .filter(([_, config]) => config.enabled(settings))
    .map(([id, config]) => ({ id: id as SidebarSection, ...config }));
  const tucked = focus.shortSettings && !showMore;
  const sections = tucked
    ? all.filter((s) => !RARELY_CHANGED.has(s.id) || s.id === activeSection)
    : all;
  const hiddenCount = all.length - sections.length;
  const activeIndex = Math.max(
    0,
    sections.findIndex((s) => s.id === activeSection),
  );

  const pushToTalk = settings?.bindings?.transcribe?.current_binding;

  return (
    <aside className="flex flex-col w-[212px] shrink-0 h-full bg-sidebar border-e border-line">
      <div className="h-[56px] flex items-center px-5">
        <VoicyWordmark height={19} className="text-text" />
      </div>

      <nav className="relative px-3 pt-1" aria-label={t("sidebar.navigation")}>
        {/* Selection pill: glides to the active row. */}
        <div
          aria-hidden
          className="absolute inset-x-3 top-1 rounded-[8px] bg-surface shadow-[var(--shadow-card)] transition-transform duration-[420ms] ease-[var(--ease-glide)] motion-reduce:transition-none"
          style={{
            height: ROW,
            transform: `translateY(${activeIndex * (ROW + GAP)}px)`,
          }}
        />
        <ul className="relative flex flex-col" style={{ gap: GAP }}>
          {sections.map((section) => {
            const Icon = section.icon;
            const isActive = activeSection === section.id;
            return (
              <li key={section.id}>
                <button
                  type="button"
                  onClick={() => onSectionChange(section.id)}
                  aria-current={isActive ? "page" : undefined}
                  className={`w-full flex items-center gap-[10px] px-[10px] rounded-[8px] text-[13px] font-medium tracking-[-0.01em] cursor-pointer transition-colors duration-200 outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/40 ${
                    isActive
                      ? "text-text"
                      : "text-ink-2 hover:text-text hover:bg-wash"
                  }`}
                  style={{ height: ROW }}
                >
                  <Icon
                    size={16}
                    strokeWidth={1.75}
                    className={`shrink-0 transition-colors ${isActive ? "text-logo-primary" : ""}`}
                  />
                  <span className="truncate">{t(section.labelKey)}</span>
                </button>
              </li>
            );
          })}
        </ul>
        {focus.shortSettings && (hiddenCount > 0 || showMore) && (
          <button
            type="button"
            onClick={() => setShowMore((v) => !v)}
            className="mt-1 w-full px-[10px] h-[28px] rounded-[8px] text-start text-[12px] text-ink-3 hover:text-text hover:bg-wash cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/40"
          >
            {showMore ? t("sidebar.fewerSettings") : t("sidebar.moreSettings")}
          </button>
        )}
      </nav>

      <div className="mt-auto p-3 space-y-2">
        {focusReady && (
          <div className="flex items-center justify-between gap-2 rounded-[10px] px-3 h-[40px]">
            <span className="min-w-0">
              <span className="block text-[12px] font-medium text-text leading-4">
                {t("sidebar.focusMode")}
              </span>
              <span className="block text-[11px] text-ink-3 leading-4 truncate">
                {t("sidebar.focusModeHint")}
              </span>
            </span>
            <Switch
              checked={focus.on}
              onChange={(on) =>
                updateVoicy(
                  // Turning Focus mode on also switches dictation to the
                  // scannable layout; it can be changed on the Style page.
                  on
                    ? { focus_mode: true, scannable: true }
                    : { focus_mode: false },
                )
              }
              ariaLabel={t("sidebar.focusMode")}
            />
          </div>
        )}
        {pushToTalk && (
          <div className="rounded-[10px] bg-surface/70 shadow-[var(--shadow-card)] px-3 py-[10px]">
            <p className="text-[11px] leading-4 text-ink-2">
              {t("sidebar.holdToTalk")}
            </p>
            <div className="mt-[6px] flex flex-wrap items-center gap-1">
              {keycapLabels(pushToTalk, osType).map((label, i) => (
                <kbd
                  key={i}
                  className="inline-flex h-[20px] min-w-[20px] items-center justify-center rounded-[5px] border border-line bg-surface px-[6px] font-ui text-[11px] font-medium text-text shadow-[0_1px_0_var(--color-line)]"
                >
                  {label}
                </kbd>
              ))}
            </div>
          </div>
        )}
      </div>
    </aside>
  );
};
