import React from "react";
import { useTranslation } from "react-i18next";
import { useModelStore } from "@/stores/modelStore";
import { Meter, Reel } from "../deck";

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
    <section className="mt-5 rounded-panel bg-deck px-5 py-4 text-deck-ink">
      <div className="flex items-center gap-3">
        <Reel size={22} />
        <div className="min-w-0 flex-1">
          <p className="text-[14px] font-semibold">{t("home.setup.title")}</p>
          <p className="text-[12.5px] leading-[18px] text-deck-dim">
            {t("home.setup.body", { model: model?.name ?? "" })}
          </p>
        </div>
        <span className="font-mono text-[15px] font-medium tabular-nums">
          {pct}%
        </span>
      </div>
      <Meter value={pct / 100} busy tone="deck" className="mt-3 h-[8px]" />
      {progress && progress.total > 0 && (
        <p className="mt-2 text-[12px] tabular-nums text-deck-dim">
          {t("home.setup.size", {
            done: mb(progress.downloaded),
            total: mb(progress.total),
          })}
        </p>
      )}
    </section>
  );
};
