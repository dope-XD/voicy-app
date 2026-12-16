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
      className="fixed bottom-[52px] left-1/2 -translate-x-1/2 z-50 inline-flex items-center gap-2 h-[34px] rounded-full bg-pill px-[14px] text-[12px] font-medium text-pill-ink shadow-[var(--shadow-pop)] animate-tile-in"
    >
      <VoicyMark size={14} status="live" className="text-pill-ink" />
      {t("voicy.learnedToast", { word })}
    </div>
  );
};
