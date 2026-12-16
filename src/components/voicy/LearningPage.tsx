import React, { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { commands, type LearningStats } from "@/bindings";
import { Switch } from "../ui/Switch";
import { Button } from "../ui/Button";
import { Group, Row, useVoicyConfig } from "./ui";

const Stat: React.FC<{ value: string; label: string }> = ({ value, label }) => (
  <div className="flex-1 rounded-[14px] bg-surface shadow-[var(--shadow-card)] px-5 py-4">
    <div className="font-display text-[26px] leading-8 font-semibold tracking-[-0.02em] tabular-nums">
      {value}
    </div>
    <div className="mt-1 text-[12px] text-ink-2">{label}</div>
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
      <p className="-mt-2 text-[13px] leading-5 text-ink-2">
        {t("voicy.learning.intro")}
      </p>

      <section className="flex gap-3">
        <Stat
          value={nf.format(stats.words_learned)}
          label={t("voicy.learning.stats.learned")}
        />
        <Stat
          value={nf.format(stats.corrections_seen)}
          label={t("voicy.learning.stats.corrections")}
        />
        <Stat
          value={nf.format(stats.apps_with_habits)}
          label={t("voicy.learning.stats.apps")}
        />
      </section>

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
          <span className="text-[13px] tabular-nums text-ink-2">
            {nf.format(stats.dictations)}
          </span>
        </Row>
        <Row label={t("voicy.learning.words")}>
          <span className="text-[13px] tabular-nums text-ink-2">
            {nf.format(stats.words)}
          </span>
        </Row>
        <Row label={t("voicy.learning.aiShare")}>
          <span className="text-[13px] tabular-nums text-ink-2">
            {aiShare}%
          </span>
        </Row>
        <Row label={t("voicy.learning.pending")}>
          <span className="text-[13px] tabular-nums text-ink-2">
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
