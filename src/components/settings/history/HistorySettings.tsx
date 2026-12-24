import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { readFile } from "@tauri-apps/plugin-fs";
import {
  Check,
  Copy,
  Play,
  FileAudio,
  FilePlus,
  FolderOpen,
  RotateCcw,
  Star,
  Trash2,
  X,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { notify } from "@/stores/noticeStore";
import {
  commands,
  events,
  type HistoryEntry,
  type HistoryUpdatePayload,
} from "@/bindings";
import { useOsType } from "@/hooks/useOsType";
import {
  useTranscriptionJobsStore,
  type ActiveJobStatus,
} from "@/stores/transcriptionJobsStore";
import { AudioPlayer, AudioPlayerGroup } from "../../ui/AudioPlayer";
import { Button } from "../../ui/Button";
import { IconButton } from "../../ui/IconButton";
import { TextLink } from "../../ui/TextLink";
import { Reel } from "../../deck";
import { Empty } from "../../voicy/ui";
import { copyToClipboard } from "./clipboard";
import {
  pickAndTranscribeFiles,
  useFileReadsStore,
  type FileRead,
} from "./transcribeFiles";

const PAGE_SIZE = 30;

// Long text folds to this many lines until "Show more".
const FOLDED_LINES = 4;

/** An entry's line while it's being read or transcribed. */
const Working: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <p className="flex items-center gap-2 text-[14px] leading-[21px] text-ink-2">
    <Reel size={15} />
    <span className="tabular-nums">{children}</span>
  </p>
);

/** The file an entry came from. */
const Source: React.FC<{ name: string }> = ({ name }) => (
  <p
    className="mb-[2px] flex min-w-0 items-center gap-[6px] text-[12.5px] font-medium text-ink-2"
    title={name}
  >
    <FileAudio size={14} className="shrink-0" />
    <span className="truncate">{name}</span>
  </p>
);

// A dropped or picked file while its audio is read, before it's an entry.
const FileReadRow: React.FC<{ read: FileRead }> = ({ read }) => {
  const { t } = useTranslation();
  return (
    <div className="py-3 pe-4 ps-[82px]">
      <Source name={read.name} />
      <Working>{t("settings.history.readingFile")}</Working>
    </div>
  );
};

/** Entries under the day they were made, newest first. */
function byDay(entries: HistoryEntry[], locale: string) {
  const midnight = (d: Date) => {
    const day = new Date(d);
    day.setHours(0, 0, 0, 0);
    return day.getTime();
  };
  const today = midnight(new Date());
  const relative = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
  const groups: { key: number; label: string; entries: HistoryEntry[] }[] = [];
  for (const entry of entries) {
    const date = new Date(entry.timestamp * 1000);
    const key = midnight(date);
    let group = groups.find((g) => g.key === key);
    if (!group) {
      const ago = Math.round((today - key) / 86_400_000);
      const label =
        ago >= 0 && ago < 2
          ? relative.format(-ago, "day")
          : new Intl.DateTimeFormat(locale, {
              weekday: "long",
              day: "numeric",
              month: "long",
              year:
                date.getFullYear() === new Date().getFullYear()
                  ? undefined
                  : "numeric",
            }).format(date);
      group = {
        key,
        label: label.charAt(0).toLocaleUpperCase(locale) + label.slice(1),
        entries: [],
      };
      groups.push(group);
    }
    group.entries.push(entry);
  }
  return groups;
}

export const HistorySettings: React.FC = () => {
  const { t, i18n } = useTranslation();
  const osType = useOsType();
  const jobs = useTranscriptionJobsStore((state) => state.jobs);
  const reads = useFileReadsStore((state) => state.reads);
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [hasMore, setHasMore] = useState(true);
  const sentinelRef = useRef<HTMLDivElement>(null);
  const entriesRef = useRef<HistoryEntry[]>([]);
  const loadingRef = useRef(false);

  // Keep ref in sync for use in IntersectionObserver callback
  useEffect(() => {
    entriesRef.current = entries;
  }, [entries]);

  const loadPage = useCallback(async (cursor?: number) => {
    const isFirstPage = cursor === undefined;
    if (!isFirstPage && loadingRef.current) return;
    loadingRef.current = true;

    if (isFirstPage) setLoading(true);

    try {
      const result = await commands.getHistoryEntries(
        cursor ?? null,
        PAGE_SIZE,
      );
      if (result.status === "ok") {
        const { entries: newEntries, has_more } = result.data;
        setEntries((prev) => {
          if (isFirstPage) return newEntries;
          const existingIds = new Set(prev.map((entry) => entry.id));
          return [
            ...prev,
            ...newEntries.filter((entry) => !existingIds.has(entry.id)),
          ];
        });
        setHasMore(has_more);
      }
    } catch (error) {
      console.error("Failed to load history entries:", error);
    } finally {
      setLoading(false);
      loadingRef.current = false;
    }
  }, []);

  // Initial load
  useEffect(() => {
    loadPage();
  }, [loadPage]);

  // Infinite scroll via IntersectionObserver
  useEffect(() => {
    if (loading) return;

    const sentinel = sentinelRef.current;
    if (!sentinel || !hasMore) return;

    const observer = new IntersectionObserver(
      (observerEntries) => {
        const first = observerEntries[0];
        if (first.isIntersecting) {
          const lastEntry = entriesRef.current[entriesRef.current.length - 1];
          if (lastEntry) {
            loadPage(lastEntry.id);
          }
        }
      },
      { threshold: 0 },
    );

    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [loading, hasMore, loadPage]);

  // Listen for new entries added from the transcription pipeline
  useEffect(() => {
    const unlisten = events.historyUpdatePayload.listen((event) => {
      const payload: HistoryUpdatePayload = event.payload;
      if (payload.action === "added") {
        setEntries((prev) => [
          payload.entry,
          ...prev.filter((entry) => entry.id !== payload.entry.id),
        ]);
      } else if (payload.action === "updated") {
        setEntries((prev) =>
          prev.map((e) => (e.id === payload.entry.id ? payload.entry : e)),
        );
      }
      // "deleted" and "toggled" are handled by optimistic updates only,
      // so we intentionally ignore them here to avoid double-mutation.
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const toggleSaved = async (id: number) => {
    // Optimistic update
    setEntries((prev) =>
      prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
    );
    try {
      const result = await commands.toggleHistoryEntrySaved(id);
      if (result.status !== "ok") {
        // Revert on failure
        setEntries((prev) =>
          prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
        );
      }
    } catch (error) {
      console.error("Failed to toggle saved status:", error);
      // Revert on failure
      setEntries((prev) =>
        prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
      );
    }
  };

  const getAudioUrl = useCallback(
    async (fileName: string) => {
      try {
        const result = await commands.getAudioFilePath(fileName);
        if (result.status === "ok") {
          if (osType === "linux") {
            const fileData = await readFile(result.data);
            const blob = new Blob([fileData], { type: "audio/wav" });
            return URL.createObjectURL(blob);
          }
          return convertFileSrc(result.data, "asset");
        }
        return null;
      } catch (error) {
        console.error("Failed to get audio file path:", error);
        return null;
      }
    },
    [osType],
  );

  const deleteAudioEntry = async (id: number) => {
    // Optimistically remove
    setEntries((prev) => prev.filter((e) => e.id !== id));
    try {
      const result = await commands.deleteHistoryEntry(id);
      if (result.status !== "ok") {
        throw new Error(String(result.error));
      }
    } catch (error) {
      console.error("Failed to delete entry:", error);
      loadPage();
      throw error;
    }
  };

  const transcribeFile = async () => {
    try {
      await pickAndTranscribeFiles();
    } catch (error) {
      console.error("Failed to pick a file to transcribe:", error);
      notify({ title: t("settings.history.transcribeFailed") });
    }
  };

  const openRecordingsFolder = async () => {
    try {
      const result = await commands.openRecordingsFolder();
      if (result.status !== "ok") {
        throw new Error(String(result.error));
      }
    } catch (error) {
      console.error("Failed to open recordings folder:", error);
    }
  };

  const panel =
    "divide-y divide-line rounded-panel bg-surface shadow-[var(--shadow-panel)]";
  let content: React.ReactNode;

  if (loading) {
    content = (
      <div
        className={`${panel} flex items-center justify-center gap-2 py-12 text-[13px] text-ink-2`}
      >
        <Reel size={16} />
        {t("settings.history.loading")}
      </div>
    );
  } else if (entries.length === 0 && reads.length === 0) {
    content = (
      <div className={panel}>
        <Empty title={t("home.empty.title")} body={t("home.empty.body")} />
      </div>
    );
  } else {
    content = (
      <>
        <AudioPlayerGroup>
          <div className="space-y-6">
            {reads.length > 0 && (
              <div className={panel}>
                {reads.map((read) => (
                  <FileReadRow key={`read-${read.id}`} read={read} />
                ))}
              </div>
            )}
            {byDay(entries, i18n.language).map((day) => (
              <section key={day.key} className="space-y-2">
                <h2 className="px-1 text-[13px] font-semibold">{day.label}</h2>
                <div className={panel}>
                  {day.entries.map((entry) => (
                    <HistoryEntryComponent
                      key={entry.id}
                      entry={entry}
                      job={jobs[entry.id]}
                      onToggleSaved={() => toggleSaved(entry.id)}
                      getAudioUrl={getAudioUrl}
                      deleteAudio={deleteAudioEntry}
                      retryTranscription={
                        commands.retryHistoryEntryTranscription
                      }
                      cancelTranscription={
                        commands.cancelHistoryEntryTranscription
                      }
                    />
                  ))}
                </div>
              </section>
            ))}
          </div>
        </AudioPlayerGroup>
        {/* Sentinel for infinite scroll */}
        <div ref={sentinelRef} className="h-1" />
      </>
    );
  }

  return (
    <div className="w-full max-w-3xl">
      <div className="-mt-3 mb-5 flex flex-wrap items-center justify-between gap-3">
        <p className="text-[13.5px] text-ink-2">
          {t("settings.history.voicyIntro")}
        </p>
        <div className="flex items-center gap-[9px]">
          <Button size="sm" variant="secondary" onClick={transcribeFile}>
            <FilePlus size={14} strokeWidth={1.75} />
            {t("settings.history.transcribeFile")}
          </Button>
          <IconButton
            onClick={openRecordingsFolder}
            label={t("settings.history.openFolder")}
          >
            <FolderOpen size={16} strokeWidth={1.75} />
          </IconButton>
        </div>
      </div>
      {content}
    </div>
  );
};

interface HistoryEntryProps {
  entry: HistoryEntry;
  job?: ActiveJobStatus;
  onToggleSaved: () => void;
  getAudioUrl: (fileName: string) => Promise<string | null>;
  deleteAudio: (id: number) => Promise<void>;
  retryTranscription: (id: number) => Promise<void>;
  cancelTranscription: (id: number) => Promise<void>;
}

const HistoryEntryComponent: React.FC<HistoryEntryProps> = ({
  entry,
  job,
  onToggleSaved,
  getAudioUrl,
  deleteAudio,
  retryTranscription,
  cancelTranscription,
}) => {
  const { t, i18n } = useTranslation();
  const [showCopied, setShowCopied] = useState(false);
  // Pressed cancel: a running job stops after its current chunk.
  const [cancelling, setCancelling] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [overflows, setOverflows] = useState(false);
  const [playing, setPlaying] = useState(false);
  // Showing the words as spoken, instead of what Voicy made of them.
  const [asSpoken, setAsSpoken] = useState(false);
  const textRef = useRef<HTMLParagraphElement>(null);

  // Queued or being transcribed in the background.
  const retrying = job !== undefined;
  useEffect(() => {
    if (!retrying) setCancelling(false);
  }, [retrying]);
  const hasTranscription = entry.transcription_text.trim().length > 0;
  const edited = entry.post_processed_text;
  const wasEdited =
    !!edited && edited.trim() !== entry.transcription_text.trim();
  const text = (!asSpoken && edited) || entry.transcription_text;
  const folded = hasTranscription && !retrying && !expanded;

  // Offer "Show more" only when the folded text is actually cut off.
  useLayoutEffect(() => {
    const el = textRef.current;
    if (!el || !folded) return;
    const measure = () => setOverflows(el.scrollHeight > el.clientHeight + 1);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [folded, text]);

  const handleLoadAudio = useCallback(
    () => getAudioUrl(entry.file_name),
    [getAudioUrl, entry.file_name],
  );

  const handleCopyText = async () => {
    if (!hasTranscription) {
      return;
    }

    // What's on screen, so the words as spoken are one click away too.
    const copied = await copyToClipboard(text);
    if (!copied) {
      notify({ title: t("settings.history.copyError") });
      return;
    }

    setShowCopied(true);
    setTimeout(() => setShowCopied(false), 2000);
  };

  const handleDeleteEntry = async () => {
    try {
      await deleteAudio(entry.id);
    } catch (error) {
      console.error("Failed to delete entry:", error);
      notify({ title: t("settings.history.deleteError") });
    }
  };

  const time = new Intl.DateTimeFormat(i18n.language, {
    hour: "2-digit",
    minute: "2-digit",
  }).format(entry.timestamp * 1000);

  let progressText = t("settings.history.transcribing");
  if (job?.state === "queued") {
    progressText = t("settings.history.waiting");
  } else if (job?.state === "running" && job.percent > 0) {
    progressText = t("settings.history.transcribingPercent", {
      percent: job.percent,
    });
  }

  return (
    <div className="group flex items-start gap-3 py-[10px] pe-2 ps-4">
      <time
        dateTime={new Date(entry.timestamp * 1000).toISOString()}
        className="w-[56px] shrink-0 whitespace-nowrap pt-[5px] text-[12px] leading-[21px] tabular-nums text-ink-2"
      >
        {time}
      </time>
      <div className="min-w-0 flex-1 py-[4px]">
        {entry.source_name && <Source name={entry.source_name} />}
        {retrying ? (
          <Working>{progressText}</Working>
        ) : (
          <p
            dir="auto"
            ref={textRef}
            className={`text-[14px] leading-[21px] ${
              hasTranscription
                ? "cursor-text select-text whitespace-pre-wrap break-words"
                : "text-ink-2"
            }`}
            style={
              folded
                ? {
                    display: "-webkit-box",
                    WebkitLineClamp: FOLDED_LINES,
                    WebkitBoxOrient: "vertical",
                    overflow: "hidden",
                  }
                : undefined
            }
          >
            {hasTranscription
              ? text
              : entry.source_name
                ? // Cancelled, interrupted by a quit, or failed.
                  t("settings.history.notTranscribed")
                : t("settings.history.transcriptionFailed")}
          </p>
        )}
        {hasTranscription &&
          !retrying &&
          (expanded || overflows || wasEdited) && (
            <div className="mt-1 flex gap-4">
              {(expanded || overflows) && (
                <TextLink onClick={() => setExpanded(!expanded)}>
                  {expanded
                    ? t("settings.history.showLess")
                    : t("settings.history.showMore")}
                </TextLink>
              )}
              {wasEdited && (
                <TextLink
                  aria-pressed={asSpoken}
                  onClick={() => setAsSpoken(!asSpoken)}
                >
                  {asSpoken
                    ? t("settings.history.showEdited")
                    : t("settings.history.showSpoken")}
                </TextLink>
              )}
            </div>
          )}
        {playing && (
          <AudioPlayer
            autoPlay
            onLoadRequest={handleLoadAudio}
            className="mt-2 w-full"
          />
        )}
      </div>
      <div className="flex shrink-0 items-center">
        {/* Rarely needed ones wait for the pointer or the keyboard. */}
        <div className="flex items-center opacity-0 transition-opacity duration-100 focus-within:opacity-100 group-hover:opacity-100 pointer-coarse:opacity-100">
          <IconButton
            onClick={handleDeleteEntry}
            label={t("settings.history.delete")}
          >
            <Trash2 size={15} strokeWidth={1.75} />
          </IconButton>
          {!retrying && (
            <IconButton
              onClick={() => retryTranscription(entry.id)}
              label={t("settings.history.retranscribe")}
            >
              <RotateCcw size={15} strokeWidth={1.75} />
            </IconButton>
          )}
          {!entry.saved && (
            <IconButton
              onClick={onToggleSaved}
              label={t("settings.history.save")}
            >
              <Star size={15} strokeWidth={1.75} />
            </IconButton>
          )}
        </div>
        {entry.saved && (
          <IconButton
            onClick={onToggleSaved}
            label={t("settings.history.unsave")}
            className="text-text"
          >
            <Star size={15} fill="currentColor" />
          </IconButton>
        )}
        {retrying ? (
          <IconButton
            onClick={() => {
              setCancelling(true);
              void cancelTranscription(entry.id);
            }}
            disabled={cancelling}
            label={t("settings.history.cancelTranscription")}
          >
            <X size={16} />
          </IconButton>
        ) : (
          <>
            <IconButton
              onClick={() => setPlaying((on) => !on)}
              aria-expanded={playing}
              label={t(
                playing
                  ? "settings.history.hidePlayer"
                  : "settings.history.listen",
              )}
            >
              <Play size={15} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              onClick={handleCopyText}
              disabled={!hasTranscription}
              label={t("settings.history.copyToClipboard")}
            >
              {showCopied ? (
                <Check size={16} strokeWidth={2.25} className="text-ok" />
              ) : (
                <Copy size={15} strokeWidth={1.75} />
              )}
            </IconButton>
          </>
        )}
      </div>
    </div>
  );
};
