import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  BookA,
  Clock3,
  GraduationCap,
  House,
  NotebookPen,
  Settings2,
  Type,
  type LucideIcon,
} from "lucide-react";
import { events } from "@/bindings";
import { useFocus, useVoicyStore } from "@/stores/voicyStore";
import { useOsType } from "../hooks/useOsType";
import { useSettings } from "../hooks/useSettings";
import { VoicyMark } from "./brand/VoicyMark";
import { VoicyWordmark } from "./brand/VoicyWordmark";
import { isSettingsSection, type SettingsSection } from "./settings/sections";
import { Keycaps } from "./shared/Keycaps";
import { Switch } from "./ui/Switch";

export type Page =
  | "home"
  | "history"
  | "notes"
  | "dictionary"
  | "style"
  | "learning";

/** Every place the window can show: the pages, and each section of Settings. */
export type SidebarSection = Page | SettingsSection;

const ITEMS: { id: Page | "settings"; label: string; icon: LucideIcon }[] = [
  { id: "home", label: "sidebar.home", icon: House },
  { id: "history", label: "sidebar.history", icon: Clock3 },
  { id: "notes", label: "sidebar.notes", icon: NotebookPen },
  { id: "dictionary", label: "sidebar.dictionary", icon: BookA },
  { id: "style", label: "sidebar.style", icon: Type },
  { id: "learning", label: "sidebar.learning", icon: GraduationCap },
  { id: "settings", label: "sidebar.general", icon: Settings2 },
];

/** The mark is the status light: its solid stroke is orange while recording. */
const StatusMark: React.FC = () => {
  const [live, setLive] = useState(false);
  useEffect(() => {
    const unlisten = events.recordingStateEvent.listen(({ payload }) => {
      setLive(payload.phase === "started" || payload.phase === "locked");
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);
  return <VoicyMark size={24} status={live ? "live" : "idle"} />;
};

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
  const inSettings = isSettingsSection(activeSection);
  const pushToTalk = settings?.bindings?.transcribe?.current_binding;

  return (
    <aside className="flex h-full w-[196px] shrink-0 flex-col border-e border-line bg-sidebar">
      <div className="flex h-[60px] items-center gap-[9px] px-[18px] text-text">
        <StatusMark />
        <VoicyWordmark height={17} />
      </div>

      <nav className="px-[10px]" aria-label={t("sidebar.navigation")}>
        <ul className="flex flex-col gap-[2px]">
          {ITEMS.map(({ id, label, icon: Icon }) => {
            const active =
              id === "settings" ? inSettings : activeSection === id;
            return (
              <li key={id}>
                <button
                  type="button"
                  onClick={() => {
                    if (!active)
                      onSectionChange(id === "settings" ? "general" : id);
                  }}
                  aria-current={active ? "page" : undefined}
                  className={`flex h-[34px] w-full cursor-pointer items-center gap-[10px] rounded-control px-[10px] text-[13.5px] outline-none transition-colors duration-100 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus ${
                    active
                      ? "bg-control font-semibold text-control-ink"
                      : "font-medium text-ink-2 hover:bg-line hover:text-text"
                  }`}
                >
                  <Icon size={16} strokeWidth={1.75} className="shrink-0" />
                  <span className="truncate">{t(label)}</span>
                </button>
              </li>
            );
          })}
        </ul>
      </nav>

      <div className="mt-auto space-y-3 px-[18px] pb-4 pt-3">
        {/* Home says it already, in its first line. */}
        {pushToTalk && activeSection !== "home" && (
          <div>
            <p className="text-[12px] leading-4 text-ink-2">
              {t("sidebar.holdToTalk")}
            </p>
            <Keycaps
              binding={pushToTalk}
              osType={osType}
              size="xs"
              className="mt-2 flex-wrap"
            />
          </div>
        )}
        {focusReady && (
          <div className="flex items-center justify-between gap-2 border-t border-line pt-3">
            <span className="min-w-0">
              <span className="block text-[12.5px] font-medium leading-4 text-text">
                {t("sidebar.focusMode")}
              </span>
              <span className="block text-[11.5px] leading-4 text-ink-2">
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
      </div>
    </aside>
  );
};
