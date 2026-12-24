import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { VoicyMark } from "../brand/VoicyMark";
import { useFocus } from "@/stores/voicyStore";

/** A quiet pill that confirms a word Voicy just learned from your fix. */
export const LearnedToast: React.FC = () => {
  const { t } = useTranslation();
  const [word, setWord] = useState<string | null>(null);

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const unlisten = listen<{ heard: string; written: string }>(
      "voicy-learned",
      (event) => {
        setWord(event.payload.written);
        clearTimeout(timer);
        timer = setTimeout(() => setWord(null), 3200);
      },
    );
    return () => {
      clearTimeout(timer);
      unlisten.then((fn) => fn());
    };
  }, []);

  // Focus mode: no pop-ups; learned words wait quietly on the Learning page.
  const focus = useFocus();
  if (!word || focus.on) return null;
  return (
    <div
      role="status"
      className="fixed inset-x-0 bottom-[54px] mx-auto w-fit z-50 inline-flex items-center gap-2 h-[34px] rounded-control bg-deck px-[13px] text-[13px] font-medium text-deck-ink shadow-[var(--shadow-pop)] animate-rise"
    >
      <VoicyMark size={16} className="text-deck-ink" />
      {t("voicy.learnedToast", { word })}
    </div>
  );
};
