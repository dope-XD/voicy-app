import React from "react";
import { useTranslation } from "react-i18next";
import { useModelStore } from "@/stores/modelStore";
import { VoicyMark } from "../brand/VoicyMark";

/**
 * Shown on Home while Voicy downloads the speech model it picked for this
 * computer on first run. Disappears once the model is ready.
 */
export const SetupCard: React.FC = () => {
  const { t } = useTranslation();
  const { models, downloadProgress, downloadingModels } = useModelStore();
  const id = Object.keys(downloadingModels)[0];
  if (!id) return null;
  const progress = downloadProgress[id];
  const model = models.find((m) => m.id === id);
  const pct = Math.round(progress?.percentage ?? 0);
  const mb = (n: number) => Math.round(n / (1024 * 1024));

  return (
    <section className="mt-7 rounded-[14px] bg-surface shadow-[var(--shadow-card)] px-5 py-4 animate-page">
      <div className="flex items-center gap-3">
        <VoicyMark
          size={22}
          status="busy"
          className="text-text animate-pulse"
        />
        <div className="min-w-0 flex-1">
          <p className="text-[14px] font-medium text-text">
            {t("home.setup.title")}
          </p>
          <p className="text-[12px] text-ink-2 truncate">
            {t("home.setup.body", { model: model?.name ?? "" })}
          </p>
        </div>
        <span className="text-[13px] font-medium tabular-nums text-ink-2">
          {pct}%
        </span>
      </div>
      <div className="mt-3 h-[4px] rounded-full bg-wash overflow-hidden">
        <div
          className="h-full rounded-full bg-logo-primary transition-[width] duration-500 ease-[var(--ease-glide)]"
          style={{ width: `${pct}%` }}
        />
      </div>
      {progress && progress.total > 0 && (
        <p className="mt-2 text-[11px] text-ink-3 tabular-nums">
          {t("home.setup.size", {
            done: mb(progress.downloaded),
            total: mb(progress.total),
          })}
        </p>
      )}
    </section>
  );
};
