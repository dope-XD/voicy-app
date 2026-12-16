import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy, Trash2 } from "lucide-react";

const KEY = "voicy.notes";

/** A scratchpad to dictate into: thoughts first, polish later. Saved locally. */
export const NotesPage: React.FC = () => {
  const { t } = useTranslation();
  const [text, setText] = useState(() => localStorage.getItem(KEY) ?? "");
  const [copied, setCopied] = useState(false);
  const ref = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    const id = setTimeout(() => localStorage.setItem(KEY, text), 250);
    return () => clearTimeout(id);
  }, [text]);

  useEffect(() => {
    ref.current?.focus();
  }, []);

  const words = text.trim() ? text.trim().split(/\s+/).length : 0;

  return (
    <div className="w-full max-w-3xl flex flex-col gap-3 h-[calc(100vh-170px)] min-h-[320px]">
      <p className="-mt-2 text-[13px] leading-5 text-ink-2">
        {t("voicy.notes.intro")}
      </p>
      <div className="flex-1 flex flex-col rounded-[14px] bg-surface shadow-[var(--shadow-card)] overflow-hidden">
        <textarea
          ref={ref}
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={t("voicy.notes.placeholder")}
          spellCheck
          className="flex-1 resize-none bg-transparent px-6 py-5 text-[15px] leading-[25px] text-text placeholder:text-ink-3 outline-none select-text"
        />
        <div className="flex items-center justify-between border-t border-line px-4 h-[40px]">
          <span className="text-[12px] text-ink-3 tabular-nums">
            {t("voicy.notes.words", { count: words })}
          </span>
          <div className="flex items-center gap-1">
            <button
              type="button"
              disabled={!text}
              onClick={async () => {
                await navigator.clipboard.writeText(text);
                setCopied(true);
                setTimeout(() => setCopied(false), 1400);
              }}
              className="h-7 inline-flex items-center gap-[6px] rounded-[7px] px-[9px] text-[12px] text-ink-2 hover:bg-wash hover:text-text disabled:opacity-40 transition-colors cursor-pointer"
            >
              {copied ? (
                <Check size={14} className="text-moss" />
              ) : (
                <Copy size={13} strokeWidth={1.75} />
              )}
              {t("voicy.notes.copy")}
            </button>
            <button
              type="button"
              disabled={!text}
              onClick={() => {
                setText("");
                ref.current?.focus();
              }}
              className="h-7 inline-flex items-center gap-[6px] rounded-[7px] px-[9px] text-[12px] text-ink-2 hover:bg-wash hover:text-error disabled:opacity-40 transition-colors cursor-pointer"
            >
              <Trash2 size={13} strokeWidth={1.75} />
              {t("voicy.notes.clear")}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};

export default NotesPage;
