import React, { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { ArrowRight, X } from "lucide-react";
import { commands, type Replacement, type Snippet } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { Input } from "../ui/Input";
import { Textarea } from "../ui/Textarea";
import { Button } from "../ui/Button";
import { Empty, Group, Segmented, Tag } from "./ui";

type Tab = "words" | "replacements" | "snippets";

const RemoveButton: React.FC<{ label: string; onClick: () => void }> = ({
  label,
  onClick,
}) => (
  <button
    type="button"
    onClick={onClick}
    aria-label={label}
    className="size-7 shrink-0 inline-flex items-center justify-center rounded-[7px] text-ink-3 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 hover:bg-wash hover:text-text transition-[opacity,color,background-color] cursor-pointer"
  >
    <X size={14} strokeWidth={2} />
  </button>
);

const Words: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting } = useSettings();
  const words: string[] = getSetting("custom_words") ?? [];
  const [draft, setDraft] = useState("");

  const add = () => {
    const w = draft.trim();
    if (!w || words.some((x) => x.toLowerCase() === w.toLowerCase())) return;
    updateSetting("custom_words", [...words, w]);
    setDraft("");
  };

  return (
    <Group footer={t("voicy.dictionary.wordsFooter")}>
      <form
        className="flex items-center gap-2 px-4 py-3"
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <Input
          className="flex-1"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          placeholder={t("voicy.dictionary.wordPlaceholder")}
        />
        <Button type="submit" variant="secondary" disabled={!draft.trim()}>
          {t("voicy.dictionary.add")}
        </Button>
      </form>
      {words.length === 0 ? (
        <Empty
          title={t("voicy.dictionary.wordsEmptyTitle")}
          body={t("voicy.dictionary.wordsEmptyBody")}
        />
      ) : (
        <div className="flex flex-wrap gap-[6px] px-4 py-3">
          {words.map((w) => (
            <span
              key={w}
              className="group inline-flex items-center gap-1 h-[26px] rounded-full bg-background pl-[11px] pr-[3px] text-[12px] text-text"
            >
              {w}
              <button
                type="button"
                aria-label={t("voicy.dictionary.remove")}
                onClick={() =>
                  updateSetting(
                    "custom_words",
                    words.filter((x) => x !== w),
                  )
                }
                className="size-5 inline-flex items-center justify-center rounded-full text-ink-3 hover:bg-wash hover:text-text cursor-pointer"
              >
                <X size={11} strokeWidth={2.2} />
              </button>
            </span>
          ))}
        </div>
      )}
    </Group>
  );
};

const Replacements: React.FC = () => {
  const { t } = useTranslation();
  const [items, setItems] = useState<Replacement[]>([]);
  const [heard, setHeard] = useState("");
  const [written, setWritten] = useState("");

  const load = useCallback(async () => {
    const r = await commands.voicyListReplacements();
    if (r.status === "ok") setItems(r.data);
  }, []);

  useEffect(() => {
    load();
    const un = listen("voicy-learned", () => load());
    return () => {
      un.then((f) => f());
    };
  }, [load]);

  const add = async () => {
    if (!heard.trim() || !written.trim()) return;
    await commands.voicyAddReplacement(heard, written);
    setHeard("");
    setWritten("");
    load();
  };

  return (
    <Group footer={t("voicy.dictionary.replacementsFooter")}>
      <form
        className="flex items-center gap-2 px-4 py-3"
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <Input
          className="flex-1 min-w-0"
          value={heard}
          onChange={(e) => setHeard(e.target.value)}
          placeholder={t("voicy.dictionary.heardPlaceholder")}
        />
        <ArrowRight size={14} className="shrink-0 text-ink-3" />
        <Input
          className="flex-1 min-w-0"
          value={written}
          onChange={(e) => setWritten(e.target.value)}
          placeholder={t("voicy.dictionary.writtenPlaceholder")}
        />
        <Button
          type="submit"
          variant="secondary"
          disabled={!heard.trim() || !written.trim()}
        >
          {t("voicy.dictionary.add")}
        </Button>
      </form>
      {items.length === 0 ? (
        <Empty
          title={t("voicy.dictionary.replacementsEmptyTitle")}
          body={t("voicy.dictionary.replacementsEmptyBody")}
        />
      ) : (
        items.map((r) => (
          <div
            key={r.id}
            className={`group flex items-center gap-3 px-4 min-h-[44px] ${r.active ? "" : "opacity-60"}`}
          >
            <span className="min-w-0 flex-1 truncate text-[13px] text-ink-2 line-through decoration-ink-3/60">
              {r.heard}
            </span>
            <ArrowRight size={13} className="shrink-0 text-ink-3" />
            <span className="min-w-0 flex-1 truncate text-[13px] font-medium text-text">
              {r.written}
            </span>
            <span className="shrink-0 w-[118px] flex justify-end">
              {r.source === "learned" ? (
                r.active ? (
                  <Tag tone="accent">{t("voicy.dictionary.learned")}</Tag>
                ) : (
                  <Tag tone="muted">{t("voicy.dictionary.waiting")}</Tag>
                )
              ) : (
                <Tag>{t("voicy.dictionary.yours")}</Tag>
              )}
            </span>
            <RemoveButton
              label={t("voicy.dictionary.remove")}
              onClick={async () => {
                await commands.voicyDeleteReplacement(r.id);
                load();
              }}
            />
          </div>
        ))
      )}
    </Group>
  );
};

const Snippets: React.FC = () => {
  const { t } = useTranslation();
  const [items, setItems] = useState<Snippet[]>([]);
  const [trigger, setTrigger] = useState("");
  const [expansion, setExpansion] = useState("");

  const load = useCallback(async () => {
    const r = await commands.voicyListSnippets();
    if (r.status === "ok") setItems(r.data);
  }, []);
  useEffect(() => {
    load();
  }, [load]);

  const add = async () => {
    if (!trigger.trim() || !expansion.trim()) return;
    await commands.voicyAddSnippet(trigger, expansion);
    setTrigger("");
    setExpansion("");
    load();
  };

  return (
    <Group footer={t("voicy.dictionary.snippetsFooter")}>
      <form
        className="flex flex-col gap-2 px-4 py-3"
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <Input
          value={trigger}
          onChange={(e) => setTrigger(e.target.value)}
          placeholder={t("voicy.dictionary.triggerPlaceholder")}
        />
        <Textarea
          rows={3}
          value={expansion}
          onChange={(e) => setExpansion(e.target.value)}
          placeholder={t("voicy.dictionary.expansionPlaceholder")}
        />
        <div className="flex justify-end">
          <Button
            type="submit"
            variant="secondary"
            disabled={!trigger.trim() || !expansion.trim()}
          >
            {t("voicy.dictionary.addSnippet")}
          </Button>
        </div>
      </form>
      {items.length === 0 ? (
        <Empty
          title={t("voicy.dictionary.snippetsEmptyTitle")}
          body={t("voicy.dictionary.snippetsEmptyBody")}
        />
      ) : (
        items.map((s) => (
          <div key={s.id} className="group flex items-start gap-3 px-4 py-3">
            <div className="min-w-0 flex-1">
              <div className="text-[13px] font-medium text-text">
                “{s.trigger}”
              </div>
              <div className="mt-[2px] text-[12px] leading-[18px] text-ink-2 whitespace-pre-wrap line-clamp-3">
                {s.expansion}
              </div>
            </div>
            <RemoveButton
              label={t("voicy.dictionary.remove")}
              onClick={async () => {
                await commands.voicyDeleteSnippet(s.id);
                load();
              }}
            />
          </div>
        ))
      )}
    </Group>
  );
};

export const DictionaryPage: React.FC = () => {
  const { t } = useTranslation();
  const [tab, setTab] = useState<Tab>("replacements");
  return (
    <div className="w-full max-w-3xl flex flex-col gap-5">
      <p className="-mt-2 text-[13px] leading-5 text-ink-2">
        {t("voicy.dictionary.intro")}
      </p>
      <div className="self-start">
        <Segmented
          ariaLabel={t("voicy.dictionary.title")}
          value={tab}
          onChange={setTab}
          options={[
            {
              value: "replacements",
              label: t("voicy.dictionary.tabs.replacements"),
            },
            { value: "words", label: t("voicy.dictionary.tabs.words") },
            { value: "snippets", label: t("voicy.dictionary.tabs.snippets") },
          ]}
        />
      </div>
      <div key={tab} className="animate-page">
        {tab === "words" ? (
          <Words />
        ) : tab === "snippets" ? (
          <Snippets />
        ) : (
          <Replacements />
        )}
      </div>
    </div>
  );
};

export default DictionaryPage;
