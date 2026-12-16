import React, { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy } from "lucide-react";
import { commands, events, type HistoryEntry } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { keycapLabels } from "@/lib/utils/keyboard";
import { VoicyMark } from "../brand/VoicyMark";
import { SetupCard } from "./SetupCard";
import { useFocus } from "@/stores/voicyStore";

/** How far back the dashboard reads; a week of heavy use fits easily. */
const HISTORY_WINDOW = 500;
const WEEK_MS = 7 * 24 * 60 * 60 * 1000;
/** Average typing speed used for the "time saved" estimate. */
const TYPING_WPM = 40;
/** Average speaking speed while dictating. */
const SPEAKING_WPM = 150;

const textOf = (e: HistoryEntry) =>
  (e.post_processed_text ?? e.transcription_text ?? "").trim();
const wordCount = (s: string) =>
  s ? s.split(/\s+/).filter(Boolean).length : 0;
/** Timestamps are stored in seconds. */
const msOf = (e: HistoryEntry) =>
  e.timestamp < 1e12 ? e.timestamp * 1000 : e.timestamp;

function greetingKey(now: Date): string {
  const h = now.getHours();
  if (h < 5) return "home.greeting.night";
  if (h < 12) return "home.greeting.morning";
  if (h < 17) return "home.greeting.afternoon";
  if (h < 22) return "home.greeting.evening";
  return "home.greeting.night";
}

const Keys: React.FC<{ binding?: string; large?: boolean }> = ({
  binding,
  large,
}) => {
  const osType = useOsType();
  if (!binding) return <span className="text-ink-3">—</span>;
  return (
    <span className="inline-flex items-center gap-1">
      {keycapLabels(binding, osType).map((label, i) => (
        <kbd
          key={i}
          className={`inline-flex items-center justify-center border border-line bg-surface font-ui font-medium text-text shadow-[0_1px_0_var(--color-line)] ${
            large
              ? "h-[34px] min-w-[34px] rounded-[8px] px-[10px] text-[15px]"
              : "h-[22px] min-w-[22px] rounded-[6px] px-[7px] text-[12px]"
          }`}
        >
          {label}
        </kbd>
      ))}
    </span>
  );
};

const Stat: React.FC<{ value: string; label: string; delay: number }> = ({
  value,
  label,
  delay,
}) => (
  <div
    className="flex-1 rounded-[14px] bg-surface shadow-[var(--shadow-card)] px-5 py-4 animate-page"
    style={{ animationDelay: `${delay}ms` }}
  >
    <div className="font-display text-[28px] leading-8 font-semibold tracking-[-0.02em] tabular-nums">
      {value}
    </div>
    <div className="mt-1 text-[12px] text-ink-2">{label}</div>
  </div>
);

export const HomePage: React.FC = () => {
  const { t, i18n } = useTranslation();
  const { settings } = useSettings();
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loaded, setLoaded] = useState(false);
  const [copiedId, setCopiedId] = useState<number | null>(null);

  const load = useCallback(async () => {
    const result = await commands.getHistoryEntries(null, HISTORY_WINDOW);
    if (result.status === "ok") setEntries(result.data.entries);
    setLoaded(true);
  }, []);

  useEffect(() => {
    load();
    const unlisten = events.historyUpdatePayload.listen(() => load());
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [load]);

  const stats = useMemo(() => {
    const since = Date.now() - WEEK_MS;
    const week = entries.filter((e) => msOf(e) >= since && textOf(e));
    const words = week.reduce((n, e) => n + wordCount(textOf(e)), 0);
    const savedMin = words / TYPING_WPM - words / SPEAKING_WPM;
    return { words, dictations: week.length, savedMin: Math.max(0, savedMin) };
  }, [entries]);

  const recent = useMemo(
    () => entries.filter((e) => textOf(e)).slice(0, 6),
    [entries],
  );

  const nf = useMemo(
    () => new Intl.NumberFormat(i18n.language),
    [i18n.language],
  );
  const rtf = useMemo(
    () => new Intl.RelativeTimeFormat(i18n.language, { numeric: "auto" }),
    [i18n.language],
  );
  const ago = (ms: number) => {
    const s = Math.round((ms - Date.now()) / 1000);
    if (s > -60) return t("home.justNow");
    if (s > -3600) return rtf.format(Math.round(s / 60), "minute");
    if (s > -86400) return rtf.format(Math.round(s / 3600), "hour");
    return rtf.format(Math.round(s / 86400), "day");
  };

  const saved =
    stats.savedMin >= 60
      ? t("home.hours", { count: Number((stats.savedMin / 60).toFixed(1)) })
      : t("home.minutes", { count: Math.round(stats.savedMin) });

  const copy = async (entry: HistoryEntry) => {
    await navigator.clipboard.writeText(textOf(entry));
    setCopiedId(entry.id);
    setTimeout(() => setCopiedId((id) => (id === entry.id ? null : id)), 1400);
  };

  const b = settings?.bindings;
  const focus = useFocus();
  const [showKeys, setShowKeys] = useState(false);

  const shortcuts = (
    <section
      className="mt-3 rounded-[14px] bg-surface shadow-[var(--shadow-card)] animate-page"
      style={focus.on ? undefined : { animationDelay: "210ms" }}
    >
      {[
        ["home.keys.pushToTalk", b?.transcribe?.current_binding],
        ["home.keys.handsFree", b?.hands_free?.current_binding],
        ["home.keys.command", b?.command_mode?.current_binding],
        ["home.keys.pasteLast", b?.paste_last?.current_binding],
        ["home.keys.cancel", b?.cancel?.current_binding],
      ].map(([label, binding], i) => (
        <div
          key={label}
          className={`flex items-center justify-between px-5 h-[46px] ${i > 0 ? "border-t border-line" : ""}`}
        >
          <span className="text-[13px] text-text">{t(label as string)}</span>
          <Keys binding={binding as string | undefined} />
        </div>
      ))}
    </section>
  );

  // Focus mode: one thing per card, the shortcut always in view, the last
  // result one click away, nothing that moves or counts down
  // (docs/ADHD-DESIGN.md).
  if (focus.on) {
    const last = recent[0];
    return (
      <div className="w-full max-w-[600px] mx-auto pt-6 pb-10">
        <h1 className="font-display text-[28px] leading-9 font-semibold tracking-[-0.025em] animate-page">
          {t(greetingKey(new Date()))}
        </h1>

        <SetupCard />

        <section className="mt-6 rounded-[16px] bg-surface shadow-[var(--shadow-card)] px-7 py-7 animate-page">
          <p className="text-[13px] font-medium text-ink-2">
            {t("home.focus.holdToTalk")}
          </p>
          <div className="mt-3">
            <Keys binding={b?.transcribe?.current_binding} large />
          </div>
          <p className="mt-4 text-[14px] leading-[22px] text-ink-2 max-w-[440px]">
            {t("home.focus.howItWorks")}
          </p>
        </section>

        <section className="mt-4 rounded-[16px] bg-surface shadow-[var(--shadow-card)] px-7 py-6 animate-page">
          <div className="flex items-center justify-between gap-4">
            <h2 className="text-[13px] font-medium text-ink-2">
              {t("home.focus.last")}
            </h2>
            {last && (
              <button
                type="button"
                onClick={() => copy(last)}
                className="inline-flex items-center gap-[6px] h-[30px] px-3 rounded-[8px] border border-line text-[13px] font-medium text-text hover:bg-wash cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/40"
              >
                {copiedId === last.id ? (
                  <Check size={14} strokeWidth={2} className="text-moss" />
                ) : (
                  <Copy size={14} strokeWidth={1.75} />
                )}
                {copiedId === last.id ? t("home.copied") : t("home.copy")}
              </button>
            )}
          </div>
          {last ? (
            <>
              <p className="mt-3 text-[15px] leading-[24px] text-text whitespace-pre-line line-clamp-[10] select-text cursor-text">
                {textOf(last)}
              </p>
              {b?.paste_last?.current_binding && (
                <p className="mt-4 text-[12px] text-ink-3 flex flex-wrap items-center gap-x-2 gap-y-1">
                  <span>{t("home.focus.wrongPlace")}</span>
                  <Keys binding={b.paste_last.current_binding} />
                </p>
              )}
            </>
          ) : (
            <p className="mt-3 text-[14px] text-ink-2">
              {t("home.empty.body")}
            </p>
          )}
        </section>

        {stats.words > 0 && (
          <p className="mt-5 px-1 text-[13px] text-ink-2">
            {t("home.focus.saved", { time: saved })}
          </p>
        )}

        <button
          type="button"
          onClick={() => setShowKeys((v) => !v)}
          aria-expanded={showKeys}
          className="mt-4 px-1 text-[13px] font-medium text-ink-2 hover:text-text cursor-pointer outline-none focus-visible:underline"
        >
          {showKeys
            ? t("home.focus.hideShortcuts")
            : t("home.focus.allShortcuts")}
        </button>
        {showKeys && shortcuts}
      </div>
    );
  }

  return (
    <div className="w-full max-w-[680px] mx-auto pt-6 pb-10">
      <header className="animate-page">
        <h1 className="font-display text-[30px] leading-9 font-semibold tracking-[-0.025em]">
          {t(greetingKey(new Date()))}
        </h1>
        <p className="mt-1 text-[15px] text-ink-2 flex flex-wrap items-center gap-x-2 gap-y-1">
          <span>{t("home.subtitleBefore")}</span>
          <Keys binding={b?.transcribe?.current_binding} />
          <span>{t("home.subtitleAfter")}</span>
        </p>
      </header>

      <SetupCard />

      <section className="mt-7 flex gap-3">
        <Stat
          value={nf.format(stats.words)}
          label={t("home.stats.words")}
          delay={60}
        />
        <Stat
          value={nf.format(stats.dictations)}
          label={t("home.stats.dictations")}
          delay={110}
        />
        <Stat value={saved} label={t("home.stats.saved")} delay={160} />
      </section>

      {shortcuts}

      <section
        className="mt-8 animate-page"
        style={{ animationDelay: "260ms" }}
      >
        <h2 className="px-1 text-[13px] font-semibold text-ink-2">
          {t("home.recent")}
        </h2>
        {loaded && recent.length === 0 ? (
          <div className="mt-3 rounded-[14px] bg-surface shadow-[var(--shadow-card)] px-6 py-10 flex flex-col items-center text-center">
            <VoicyMark size={36} accent className="text-text" />
            <p className="mt-4 text-[15px] font-medium">
              {t("home.empty.title")}
            </p>
            <p className="mt-1 text-[13px] text-ink-2 max-w-[320px]">
              {t("home.empty.body")}
            </p>
          </div>
        ) : (
          <ul className="mt-3 rounded-[14px] bg-surface shadow-[var(--shadow-card)] overflow-hidden">
            {recent.map((entry, i) => (
              <li
                key={entry.id}
                className={`group flex items-start gap-4 px-5 py-[14px] transition-colors hover:bg-wash ${i > 0 ? "border-t border-line" : ""}`}
              >
                <p className="flex-1 min-w-0 text-[14px] leading-[21px] text-text line-clamp-2 select-text cursor-text">
                  {textOf(entry)}
                </p>
                <div className="shrink-0 flex items-center gap-2 pt-[1px]">
                  <span className="text-[12px] text-ink-3 tabular-nums">
                    {ago(msOf(entry))}
                  </span>
                  <button
                    type="button"
                    onClick={() => copy(entry)}
                    aria-label={t("home.copy")}
                    className="size-7 inline-flex items-center justify-center rounded-[7px] text-ink-2 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 hover:bg-wash hover:text-text transition-[opacity,color,background-color] duration-200 cursor-pointer"
                  >
                    {copiedId === entry.id ? (
                      <Check size={15} strokeWidth={2} className="text-moss" />
                    ) : (
                      <Copy size={14} strokeWidth={1.75} />
                    )}
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
};

export default HomePage;
