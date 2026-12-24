import React, { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy } from "lucide-react";
import { commands, events, type HistoryEntry } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { useCopy } from "@/hooks/useCopy";
import { VoicyMark } from "../brand/VoicyMark";
import { Counter } from "../deck";
import { Keycaps } from "../shared/Keycaps";
import { Button } from "../ui/Button";
import { IconButton } from "../ui/IconButton";
import { TextLink } from "../ui/TextLink";
import { SetupCard } from "./SetupCard";
import { WeekMeter } from "./WeekMeter";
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

const Keys: React.FC<{ binding?: string; size?: "xs" | "lg" }> = ({
  binding,
  size = "xs",
}) => {
  const osType = useOsType();
  if (!binding) return <span className="text-ink-3">—</span>;
  return <Keycaps binding={binding} osType={osType} size={size} />;
};

/** A small reading on the deck: number over its name. */
const Reading: React.FC<{ value: string; label: string }> = ({
  value,
  label,
}) => (
  <div>
    <dd className="text-[17px] font-semibold leading-6 text-deck-ink tabular-nums">
      {value}
    </dd>
    <dt className="text-[12px] leading-4 text-deck-dim">{label}</dt>
  </div>
);

export const HomePage: React.FC = () => {
  const { t, i18n } = useTranslation();
  const { settings } = useSettings();
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loaded, setLoaded] = useState(false);
  const { copied: copiedId, copy: copyText } = useCopy<number>();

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
    const short = new Intl.DateTimeFormat(i18n.language, { weekday: "narrow" });
    const long = new Intl.DateTimeFormat(i18n.language, { weekday: "long" });
    const days = Array.from({ length: 7 }, (_, i) => {
      const day = new Date();
      day.setHours(0, 0, 0, 0);
      day.setDate(day.getDate() - (6 - i));
      const next = new Date(day);
      next.setDate(next.getDate() + 1);
      return {
        label: short.format(day),
        long: long.format(day),
        words: week
          .filter((e) => msOf(e) >= day.getTime() && msOf(e) < next.getTime())
          .reduce((n, e) => n + wordCount(textOf(e)), 0),
      };
    });
    return {
      words,
      days,
      dictations: week.length,
      savedMin: Math.max(0, savedMin),
    };
  }, [entries, i18n.language]);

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

  const copy = (entry: HistoryEntry) => copyText(entry.id, textOf(entry));

  const b = settings?.bindings;
  const focus = useFocus();
  const [showKeys, setShowKeys] = useState(false);

  const shortcuts = (
    <div className="divide-y divide-line rounded-panel bg-surface shadow-[var(--shadow-panel)]">
      {(
        [
          ["home.keys.pushToTalk", b?.transcribe?.current_binding],
          ["home.keys.handsFree", b?.hands_free?.current_binding],
          ["home.keys.command", b?.command_mode?.current_binding],
          ["home.keys.pasteLast", b?.paste_last?.current_binding],
          ["home.keys.cancel", b?.cancel?.current_binding],
        ] as const
      ).map(([label, binding]) => (
        <div
          key={label}
          className="flex h-[44px] items-center justify-between px-4"
        >
          <span className="text-[13.5px] text-text">{t(label)}</span>
          <Keys binding={binding} />
        </div>
      ))}
    </div>
  );

  // Focus mode: one thing per card, the shortcut always in view, the last
  // result one click away, nothing that moves or counts down
  // (docs/ADHD-DESIGN.md).
  if (focus.on) {
    const last = recent[0];
    return (
      <div className="w-full max-w-[600px] pb-6 pt-6">
        <h1 className="text-[24px] font-semibold leading-8 tracking-[-0.015em]">
          {t(greetingKey(new Date()))}
        </h1>

        <SetupCard />

        <section className="mt-5 rounded-panel bg-surface px-6 py-6 shadow-[var(--shadow-panel)]">
          <p className="text-[13.5px] font-semibold">
            {t("home.focus.holdToTalk")}
          </p>
          <div className="mt-3">
            <Keys binding={b?.transcribe?.current_binding} size="lg" />
          </div>
          <p className="mt-5 max-w-[440px] text-[14px] leading-[22px] text-ink-2">
            {t("home.focus.howItWorks")}
          </p>
        </section>

        <section className="mt-4 rounded-panel bg-surface px-6 py-5 shadow-[var(--shadow-panel)]">
          <div className="flex min-h-[32px] items-center justify-between gap-4">
            <h2 className="text-[13.5px] font-semibold">
              {t("home.focus.last")}
            </h2>
            {last && (
              <Button variant="secondary" size="sm" onClick={() => copy(last)}>
                {copiedId === last.id ? (
                  <Check size={14} strokeWidth={2.25} className="text-ok" />
                ) : (
                  <Copy size={14} strokeWidth={1.75} />
                )}
                {copiedId === last.id ? t("home.copied") : t("home.copy")}
              </Button>
            )}
          </div>
          {last ? (
            <>
              <p
                dir="auto"
                className="mt-2 line-clamp-[10] cursor-text select-text whitespace-pre-line text-[15px] leading-[24px]"
              >
                {textOf(last)}
              </p>
              {b?.paste_last?.current_binding && (
                <p className="mt-4 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-ink-2">
                  <span>{t("home.focus.wrongPlace")}</span>
                  <Keys binding={b.paste_last.current_binding} />
                </p>
              )}
            </>
          ) : (
            <p className="mt-2 text-[14px] leading-[22px] text-ink-2">
              {t("home.empty.body")}
            </p>
          )}
        </section>

        {stats.words > 0 && (
          <p className="mt-5 px-1 text-[13px] text-ink-2">
            {t("home.focus.saved", { time: saved })}
          </p>
        )}

        <TextLink
          onClick={() => setShowKeys((v) => !v)}
          aria-expanded={showKeys}
          className="mt-3 px-1"
        >
          {showKeys
            ? t("home.focus.hideShortcuts")
            : t("home.focus.allShortcuts")}
        </TextLink>
        {showKeys && <div className="mt-3">{shortcuts}</div>}
      </div>
    );
  }

  return (
    <div className="w-full max-w-3xl pb-4 pt-6">
      <header>
        <h1 className="text-[24px] font-semibold leading-8 tracking-[-0.015em]">
          {t(greetingKey(new Date()))}
        </h1>
        <p className="mt-1 flex flex-wrap items-center gap-x-[9px] gap-y-2 text-[14.5px] leading-7 text-ink-2">
          <span>{t("home.subtitleBefore")}</span>
          <Keys binding={b?.transcribe?.current_binding} />
          <span>{t("home.subtitleAfter")}</span>
        </p>
      </header>

      <SetupCard />

      {/* The deck: this week, on a counter and an equalizer of the days. */}
      <section className="mt-5 flex flex-wrap items-end justify-between gap-x-6 gap-y-5 rounded-panel bg-deck px-5 pb-[18px] pt-5 text-deck-ink shadow-[inset_0_1px_0_rgb(255_255_255/0.07),0_0_0_1px_var(--color-deck-line)]">
        <div>
          <h2 className="text-[12.5px] text-deck-dim">
            {t("home.stats.words")}
          </h2>
          <Counter value={String(stats.words)} digits={5} className="mt-2" />
          <dl className="mt-4 flex gap-7">
            <Reading
              value={nf.format(stats.dictations)}
              label={t("home.stats.dictations")}
            />
            <Reading value={saved} label={t("home.stats.saved")} />
          </dl>
        </div>
        <WeekMeter
          days={stats.days}
          describe={(count) => t("voicy.notes.words", { count })}
        />
      </section>

      <section className="mt-7">
        <h2 className="px-1 text-[13px] font-semibold">{t("home.recent")}</h2>
        {loaded && recent.length === 0 ? (
          <div className="mt-2 flex flex-col items-center rounded-panel bg-surface px-6 py-9 text-center shadow-[var(--shadow-panel)]">
            <VoicyMark size={36} accent />
            <p className="mt-3 text-[14px] font-semibold">
              {t("home.empty.title")}
            </p>
            <p className="mt-1 max-w-[340px] text-[13px] leading-[19px] text-ink-2">
              {t("home.empty.body")}
            </p>
          </div>
        ) : (
          <ul className="mt-2 divide-y divide-line rounded-panel bg-surface shadow-[var(--shadow-panel)]">
            {recent.map((entry) => (
              <li
                key={entry.id}
                className="flex items-start gap-3 py-[10px] pe-2 ps-4"
              >
                <p
                  dir="auto"
                  className="line-clamp-2 min-w-0 flex-1 cursor-text select-text pt-[4px] text-[14px] leading-[21px]"
                >
                  {textOf(entry)}
                </p>
                <span className="shrink-0 pt-[4px] text-[12px] leading-[21px] tabular-nums text-ink-2">
                  {ago(msOf(entry))}
                </span>
                <IconButton label={t("home.copy")} onClick={() => copy(entry)}>
                  {copiedId === entry.id ? (
                    <Check size={15} strokeWidth={2.25} className="text-ok" />
                  ) : (
                    <Copy size={14} strokeWidth={1.75} />
                  )}
                </IconButton>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="mt-7">
        <h2 className="px-1 text-[13px] font-semibold">
          {t("home.shortcuts")}
        </h2>
        <div className="mt-2">{shortcuts}</div>
      </section>
    </div>
  );
};

export default HomePage;
