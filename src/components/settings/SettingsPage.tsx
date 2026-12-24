import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Search, X } from "lucide-react";
import { useOsType } from "@/hooks/useOsType";
import { useSettings } from "@/hooks/useSettings";
import { useFocus } from "@/stores/voicyStore";
import type { SidebarSection } from "../Sidebar";
import { IconButton } from "../ui/IconButton";
import { Empty } from "../voicy/ui";
import { SEARCH_INDEX } from "./searchIndex";
import { SETTINGS_SECTIONS, type SettingsSection } from "./sections";

/** Sections Focus mode tucks away: the ones people rarely change once Voicy
 *  is set up. */
const RARELY_CHANGED: ReadonlySet<string> = new Set([
  "models",
  "advanced",
  "postprocessing",
  "debug",
  "about",
]);

/** Lower case, without accents, so "taste" finds "Tästé". */
const fold = (s: string) =>
  s
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLocaleLowerCase();

/** Scrolls to a setting's row, once its page is up, and lights it briefly. */
function reveal(title: string) {
  const until = Date.now() + 1500;
  const look = () => {
    const row = [
      ...document.querySelectorAll<HTMLElement>("[data-setting]"),
    ].find((el) => el.dataset.setting === title);
    if (!row) {
      if (Date.now() < until) requestAnimationFrame(look);
      return;
    }
    row.scrollIntoView({ block: "center" });
    row.setAttribute("data-found", "");
    window.setTimeout(() => row.removeAttribute("data-found"), 1800);
  };
  requestAnimationFrame(look);
}

interface SettingsPageProps {
  section: SettingsSection;
  onSectionChange: (section: SidebarSection) => void;
  children: React.ReactNode;
}

/** Settings: its sections as a row of tabs, and one search over all of them. */
export const SettingsPage: React.FC<SettingsPageProps> = ({
  section,
  onSectionChange,
  children,
}) => {
  const { t, i18n } = useTranslation();
  const { settings } = useSettings();
  const osType = useOsType();
  const focus = useFocus();
  const [query, setQuery] = useState("");
  const [showMore, setShowMore] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  // Ctrl+F (Cmd+F) goes to the search, as in any app.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (
        (event.ctrlKey || event.metaKey) &&
        event.key.toLowerCase() === "f" &&
        !event.shiftKey
      ) {
        event.preventDefault();
        inputRef.current?.focus();
        inputRef.current?.select();
      }
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);

  const tabs = SETTINGS_SECTIONS.filter(({ id }) =>
    id === "postprocessing"
      ? settings?.post_process_enabled
      : id === "debug"
        ? settings?.debug_mode
        : true,
  );
  const tucked = focus.shortSettings && !showMore;
  const shown = tucked
    ? tabs.filter((s) => !RARELY_CHANGED.has(s.id) || s.id === section)
    : tabs;

  const words = fold(query).split(/\s+/).filter(Boolean);
  const results = useMemo(() => {
    if (words.length === 0) return [];
    const isOn = {
      linux: osType === "linux",
      macos: osType === "macos",
      experimental: settings?.experimental_enabled ?? false,
      debug: settings?.debug_mode ?? false,
    };
    return SEARCH_INDEX.filter((e) => !e.when || isOn[e.when])
      .map((e) => {
        const title = t(e.title);
        const hint = e.hint && i18n.exists(e.hint) ? t(e.hint) : "";
        const name = fold(title);
        const all = `${name} ${fold(hint)}`;
        const rank = words.every((w) => name.includes(w))
          ? 0
          : words.every((w) => all.includes(w))
            ? 1
            : 2;
        return { ...e, name: title, detail: hint, rank };
      })
      .filter((e) => e.rank < 2)
      .sort((a, b) => a.rank - b.rank)
      .slice(0, 12);
    // `words` is derived from `query`.
  }, [query, settings, osType, t, i18n]);

  const placeOf = (id: SidebarSection) => {
    const tab = SETTINGS_SECTIONS.find((s) => s.id === id);
    return tab
      ? t(tab.label)
      : t(id === "learning" ? "sidebar.learning" : "sidebar.style");
  };

  const open = (target: SidebarSection, title: string) => {
    setQuery("");
    onSectionChange(target);
    reveal(title);
  };

  const fills = section === "models" && words.length === 0;

  return (
    <div
      className={`flex w-full max-w-3xl flex-col ${fills ? "h-full min-h-0" : ""}`}
    >
      <div className="flex items-center justify-between gap-4 pt-6">
        <h1 className="text-[24px] font-semibold leading-8 tracking-[-0.015em]">
          {t("sidebar.general")}
        </h1>
        <div className="relative w-[230px]">
          <Search
            size={14}
            strokeWidth={2}
            aria-hidden="true"
            className="pointer-events-none absolute start-[10px] top-[9px] text-ink-2"
          />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Escape") setQuery("");
              if (e.key === "Enter" && results[0])
                open(results[0].section, results[0].name);
            }}
            placeholder={t("settings.page.search")}
            aria-label={t("settings.page.search")}
            className="h-[32px] w-full rounded-control border border-line-strong bg-surface ps-[31px] pe-[30px] text-[13px] text-text placeholder:text-ink-3 focus:border-focus focus:outline-none focus:ring-1 focus:ring-focus"
          />
          {query && (
            <IconButton
              label={t("settings.page.clearSearch")}
              onClick={() => {
                setQuery("");
                inputRef.current?.focus();
              }}
              className="!absolute end-[2px] top-[2px] !size-[28px]"
            >
              <X size={14} />
            </IconButton>
          )}
        </div>
      </div>

      {words.length > 0 ? (
        <div className="mt-5 pb-8">
          <div className="divide-y divide-line overflow-hidden rounded-panel bg-surface shadow-[var(--shadow-panel)]">
            {results.length === 0 ? (
              <Empty
                title={t("settings.page.noResults")}
                body={t("settings.page.noResultsHint")}
              />
            ) : (
              results.map((r) => (
                <button
                  key={`${r.section}/${r.title}`}
                  type="button"
                  onClick={() => open(r.section, r.name)}
                  className="flex w-full cursor-pointer items-center justify-between gap-6 px-4 py-[10px] text-start outline-none hover:bg-wash focus-visible:bg-wash"
                >
                  <span className="min-w-0">
                    <span className="block text-[13.5px] font-medium text-text">
                      {r.name}
                    </span>
                    {r.detail && (
                      <span className="block truncate text-[12.5px] text-ink-2">
                        {r.detail}
                      </span>
                    )}
                  </span>
                  <span className="shrink-0 text-[12px] text-ink-2">
                    {placeOf(r.section)}
                  </span>
                </button>
              ))
            )}
          </div>
        </div>
      ) : (
        <>
          <nav
            aria-label={t("sidebar.general")}
            className="mt-4 flex flex-wrap gap-x-1 border-b border-line-strong"
          >
            {shown.map(({ id, label }) => (
              <button
                key={id}
                type="button"
                onClick={() => onSectionChange(id)}
                aria-current={id === section ? "page" : undefined}
                className={`-mb-px h-[34px] cursor-pointer rounded-t-control border-b-[3px] px-[10px] text-[13.5px] outline-none transition-colors duration-100 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus ${
                  id === section
                    ? "border-control font-semibold text-text"
                    : "border-transparent font-medium text-ink-2 hover:text-text"
                }`}
              >
                {t(label)}
              </button>
            ))}
            {focus.shortSettings &&
              (showMore || shown.length < tabs.length) && (
                <button
                  type="button"
                  onClick={() => {
                    if (showMore && RARELY_CHANGED.has(section))
                      onSectionChange("general");
                    setShowMore((v) => !v);
                  }}
                  className="h-[34px] cursor-pointer px-[10px] text-[13px] text-ink-2 underline decoration-line-strong underline-offset-[3px] outline-none hover:text-text focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus"
                >
                  {t(
                    showMore ? "sidebar.fewerSettings" : "sidebar.moreSettings",
                  )}
                </button>
              )}
          </nav>
          <div
            key={section}
            className={`animate-page pt-5 ${fills ? "min-h-0 flex-1" : "pb-8"}`}
          >
            {children}
          </div>
        </>
      )}
    </div>
  );
};
