import React, { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { commands, type LearningStats } from "@/bindings";
import { Switch } from "../ui/Switch";
import { Counter } from "../deck";
import { Button } from "../ui/Button";
import { Group, Row, useVoicyConfig } from "./ui";

const Reading: React.FC<{ value: number; label: string }> = ({
  value,
  label,
}) => (
  <div>
    <dt className="text-[12.5px] leading-4 text-deck-dim">{label}</dt>
    <dd className="mt-2">
      <Counter value={String(value)} digits={3} />
    </dd>
  </div>
);

export const LearningPage: React.FC = () => {
  const { t, i18n } = useTranslation();
  const { config, update } = useVoicyConfig();
  const [stats, setStats] = useState<LearningStats | null>(null);
  const [confirming, setConfirming] = useState(false);
  const nf = useMemo(
    () => new Intl.NumberFormat(i18n.language),
    [i18n.language],
  );

  const load = useCallback(() => {
    commands.voicyLearningStats().then(setStats).catch(console.error);
  }, []);

  useEffect(() => {
    load();
    const un = listen("voicy-learned", load);
    return () => {
      un.then((f) => f());
    };
  }, [load]);

  if (!config || !stats) return null;

  const aiShare =
    stats.dictations > 0
      ? Math.round((stats.ai_cleanups / stats.dictations) * 100)
      : 0;

  return (
    <div className="w-full max-w-3xl flex flex-col gap-7">
      <p className="-mt-3 text-[13.5px] leading-5 text-ink-2">
        {t("voicy.learning.intro")}
      </p>

      <dl className="-mt-2 flex flex-wrap justify-between gap-x-8 gap-y-4 rounded-panel bg-deck px-5 pb-[18px] pt-4 shadow-[inset_0_1px_0_rgb(255_255_255/0.07),0_0_0_1px_var(--color-deck-line)]">
        <Reading
          value={stats.words_learned}
          label={t("voicy.learning.stats.learned")}
        />
        <Reading
          value={stats.corrections_seen}
          label={t("voicy.learning.stats.corrections")}
        />
        <Reading
          value={stats.apps_with_habits}
          label={t("voicy.learning.stats.apps")}
        />
      </dl>

      <Group title={t("voicy.learning.how")}>
        <Row
          label={t("voicy.learning.fromCorrections")}
          hint={t("voicy.learning.fromCorrectionsHint")}
        >
          <Switch
            checked={config.learning}
            onChange={(v) => update({ learning: v })}
            ariaLabel={t("voicy.learning.fromCorrections")}
          />
        </Row>
        <Row
          label={t("voicy.learning.habits")}
          hint={t("voicy.learning.habitsHint")}
        >
          <Switch
            checked={config.learn_habits}
            onChange={(v) => update({ learn_habits: v })}
            ariaLabel={t("voicy.learning.habits")}
          />
        </Row>
      </Group>

      <Group
        title={t("voicy.learning.usage")}
        footer={t("voicy.learning.usageFooter")}
      >
        <Row label={t("voicy.learning.dictations")}>
          <span className="text-[13.5px] tabular-nums text-text">
            {nf.format(stats.dictations)}
          </span>
        </Row>
        <Row label={t("voicy.learning.words")}>
          <span className="text-[13.5px] tabular-nums text-text">
            {nf.format(stats.words)}
          </span>
        </Row>
        <Row label={t("voicy.learning.aiShare")}>
          <span className="text-[13.5px] tabular-nums text-text">
            {aiShare}%
          </span>
        </Row>
        <Row label={t("voicy.learning.pending")}>
          <span className="text-[13.5px] tabular-nums text-text">
            {nf.format(stats.pending_words)}
          </span>
        </Row>
      </Group>

      <Group footer={t("voicy.learning.privacy")}>
        <Row
          label={t("voicy.learning.reset")}
          hint={t("voicy.learning.resetHint")}
        >
          {confirming ? (
            <div className="flex items-center gap-2 animate-fade">
              <Button variant="ghost" onClick={() => setConfirming(false)}>
                {t("voicy.learning.keep")}
              </Button>
              <Button
                variant="danger"
                onClick={async () => {
                  await commands.voicyResetLearning();
                  setConfirming(false);
                  load();
                }}
              >
                {t("voicy.learning.confirmReset")}
              </Button>
            </div>
          ) : (
            <Button variant="danger-ghost" onClick={() => setConfirming(true)}>
              {t("voicy.learning.resetButton")}
            </Button>
          )}
        </Row>
      </Group>
    </div>
  );
};

export default LearningPage;
