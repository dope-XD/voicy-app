import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy, Trash2, Undo2 } from "lucide-react";
import { useCopy } from "@/hooks/useCopy";
import { Button } from "../ui/Button";

const KEY = "voicy.notes";

/** A scratchpad to dictate into: thoughts first, polish later. Saved locally. */
export const NotesPage: React.FC = () => {
  const { t } = useTranslation();
  const [text, setText] = useState(() => localStorage.getItem(KEY) ?? "");
  const [cleared, setCleared] = useState("");
  const { copied, copy } = useCopy();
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
    <div className="w-full max-w-3xl flex flex-col gap-3 h-[calc(100vh-176px)] min-h-[320px]">
      <p className="-mt-3 text-[13.5px] leading-5 text-ink-2">
        {t("voicy.notes.intro")}
      </p>
      <div className="flex-1 flex flex-col rounded-panel bg-surface shadow-[var(--shadow-panel)] overflow-hidden">
        <textarea
          dir="auto"
          ref={ref}
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={t("voicy.notes.placeholder")}
          spellCheck
          className="flex-1 resize-none bg-transparent px-6 py-5 text-[15px] leading-[25px] text-text placeholder:text-ink-3 outline-none select-text"
        />
        <div className="flex items-center justify-between border-t border-line ps-4 pe-3 h-[48px]">
          <span className="text-[12.5px] text-ink-2 tabular-nums">
            {t("voicy.notes.words", { count: words })}
          </span>
          <div className="flex items-center gap-[9px]">
            <Button
              size="sm"
              variant="ghost"
              disabled={!text}
              onClick={() => {
                // Kept until the next change, in case it was a slip.
                setCleared(text);
                setText("");
                ref.current?.focus();
              }}
            >
              <Trash2 size={14} strokeWidth={1.75} />
              {t("voicy.notes.clear")}
            </Button>
            {cleared && !text && (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => {
                  setText(cleared);
                  ref.current?.focus();
                }}
              >
                <Undo2 size={14} strokeWidth={1.75} />
                {t("voicy.notes.undo")}
              </Button>
            )}
            <Button
              size="sm"
              variant="secondary"
              disabled={!text}
              onClick={() => copy("notes", text)}
            >
              {copied ? (
                <Check size={14} strokeWidth={2.25} className="text-ok" />
              ) : (
                <Copy size={14} strokeWidth={1.75} />
              )}
              {t("voicy.notes.copy")}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
};

export default NotesPage;
