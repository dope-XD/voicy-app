import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy } from "lucide-react";
import {
  commands,
  type EditLevel,
  type EditLevels,
  type LlmStatus,
  type Styles,
  type Tone,
} from "@/bindings";
import { Switch } from "../ui/Switch";
import { useCopy } from "@/hooks/useCopy";
import { Button } from "../ui/Button";
import { Dropdown } from "../ui/Dropdown";
import { IconButton } from "../ui/IconButton";
import { Group, Row, Segmented, useVoicyConfig } from "./ui";

const SAMPLE = "Sounds good. I'll send the deck by 5.";

/** Mirrors the backend's tone rules, for the live preview. */
function preview(tone: Tone): string {
  if (tone === "formal") return SAMPLE;
  const noStop = SAMPLE.replace(/\.$/, "");
  if (tone === "casual") return noStop;
  return noStop.replace(
    /(^|[.!?]\s+)([A-Z])(?![A-Z'])/g,
    (_, p, c) => p + c.toLowerCase(),
  );
}

const CATEGORIES: { key: keyof EditLevels; apps: string }[] = [
  { key: "personal", apps: "WhatsApp, Telegram, Discord, Signal" },
  { key: "work", apps: "Slack, Teams, Google Chat" },
  { key: "email", apps: "Gmail, Outlook, Mail" },
  { key: "code", apps: "VS Code, Cursor, Terminal" },
  { key: "other", apps: "" },
];

const LEVELS: EditLevel[] = ["none", "light", "medium", "high"];

/** The same sentence at each level, so the names mean something. */
const LevelExample: React.FC = () => {
  const { t } = useTranslation();
  const [level, setLevel] = useState<EditLevel>("high");
  return (
    <Group title={t("voicy.style.levels.title")}>
      <div className="px-4 py-4">
        <Segmented
          size="sm"
          ariaLabel={t("voicy.style.levels.title")}
          options={LEVELS.map((value) => ({
            value,
            label: t(`voicy.style.levels.${value}`),
          }))}
          value={level}
          onChange={setLevel}
        />
        <p className="mt-3 text-[13px] leading-[19px] text-ink-2">
          {t(`voicy.style.levels.${level}Hint`)}
        </p>
        <dl className="mt-4 grid grid-cols-2 gap-5 text-[13.5px] leading-[20px]">
          <div>
            <dt className="text-[12px] text-ink-2">
              {t("voicy.style.levels.said")}
            </dt>
            <dd className="mt-1 text-ink-2">
              {t("voicy.style.levels.noneExample")}
            </dd>
          </div>
          <div aria-live="polite">
            <dt className="text-[12px] text-ink-2">
              {t("voicy.style.levels.types")}
            </dt>
            <dd key={level} className="mt-1 animate-fade font-medium">
              {t(`voicy.style.levels.${level}Example`)}
            </dd>
          </div>
        </dl>
      </div>
    </Group>
  );
};

export const StylePage: React.FC = () => {
  const { t } = useTranslation();
  const { config, update } = useVoicyConfig();
  const [llm, setLlm] = useState<LlmStatus | null>(null);
  const { copied, copy } = useCopy();
  const [voiceReset, setVoiceReset] = useState(false);

  useEffect(() => {
    commands
      .voicyLlmStatus()
      .then(setLlm)
      .catch(() => setLlm(null));
  }, []);

  if (!config) return null;

  const toneOptions = [
    {
      value: "formal",
      label: t("voicy.style.tones.formal"),
      description: preview("formal"),
    },
    {
      value: "casual",
      label: t("voicy.style.tones.casual"),
      description: preview("casual"),
    },
    {
      value: "very_casual",
      label: t("voicy.style.tones.veryCasual"),
      description: preview("very_casual"),
    },
  ];

  const setTone = (key: keyof Styles, tone: Tone) =>
    update({ styles: { ...config.styles, [key]: tone } });
  const setEditLevel = (key: keyof EditLevels, level: EditLevel) =>
    update({ edit_levels: { ...config.edit_levels, [key]: level } });

  const modelOptions = (auto: string | null) => [
    {
      value: "",
      label: auto
        ? t("voicy.style.ai.auto", { model: auto })
        : t("voicy.style.ai.autoNone"),
    },
    ...(llm?.models ?? []).map((m) => ({ value: m, label: m })),
  ];

  const pullCommand = `ollama pull ${llm?.suggested_model ?? "qwen3:1.7b"}`;

  return (
    <div className="w-full max-w-3xl flex flex-col gap-7">
      <Group
        title={t("voicy.style.byApp")}
        footer={t("voicy.style.byAppFooter")}
      >
        {CATEGORIES.map(({ key, apps }) => {
          const name = t(`voicy.style.categories.${key}`);
          return (
            <div
              key={key}
              data-setting={name}
              className="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-[11px]"
            >
              <div className="min-w-[150px] flex-1">
                <div className="text-[13.5px] font-medium leading-5">
                  {name}
                </div>
                {apps && (
                  <div className="text-[12.5px] leading-[18px] text-ink-2">
                    {apps}
                  </div>
                )}
              </div>
              <Segmented
                size="sm"
                ariaLabel={`${name}: ${t("voicy.style.editing")}`}
                options={LEVELS.map((value) => ({
                  value,
                  label: t(`voicy.style.levels.${value}`),
                }))}
                value={config.edit_levels?.[key] ?? "light"}
                onChange={(level) => setEditLevel(key, level)}
              />
              <div className="w-[124px]">
                {key !== "code" && (
                  <Dropdown
                    ariaLabel={`${name}: ${t("voicy.style.tone")}`}
                    className="w-full"
                    menuClassName="end-0 w-[260px]"
                    options={toneOptions}
                    selectedValue={config.styles[key]}
                    onSelect={(tone) => setTone(key, tone as Tone)}
                  />
                )}
              </div>
            </div>
          );
        })}
      </Group>

      {/* Focus mode: the example is one more thing to read; skip it. */}
      {!config.focus_mode && <LevelExample />}

      <Group
        title={t("voicy.style.format.title")}
        footer={
          llm && !llm.format_model ? t("voicy.style.format.missing") : undefined
        }
      >
        <Row
          label={t("voicy.style.format.smart")}
          hint={t("voicy.style.format.smartHint")}
        >
          <Switch
            checked={config.smart_format}
            onChange={(v) => update({ smart_format: v })}
            ariaLabel={t("voicy.style.format.smart")}
          />
        </Row>
        <Row
          label={t("voicy.style.format.layout")}
          hint={t(
            config.scannable
              ? "voicy.style.format.scannableHint"
              : "voicy.style.format.standardHint",
          )}
        >
          <Segmented
            size="sm"
            ariaLabel={t("voicy.style.format.layout")}
            options={[
              { value: "standard", label: t("voicy.style.format.standard") },
              { value: "scannable", label: t("voicy.style.format.scannable") },
            ]}
            value={config.scannable ? "scannable" : "standard"}
            onChange={(v) => update({ scannable: v === "scannable" })}
          />
        </Row>
      </Group>

      <Group
        title={t("voicy.style.focus.title")}
        footer={t("voicy.style.focus.footer")}
      >
        <Row
          label={t("voicy.style.focus.use")}
          hint={t("voicy.style.focus.modeHint")}
        >
          <Switch
            checked={config.focus_mode}
            onChange={(on) =>
              update(
                on
                  ? { focus_mode: true, scannable: true }
                  : { focus_mode: false },
              )
            }
            ariaLabel={t("voicy.style.focus.mode")}
          />
        </Row>
        <Row
          label={t("voicy.style.focus.calmMotion")}
          hint={t("voicy.style.focus.calmMotionHint")}
        >
          <Switch
            checked={config.focus_calm_motion}
            disabled={!config.focus_mode}
            onChange={(v) => update({ focus_calm_motion: v })}
            ariaLabel={t("voicy.style.focus.calmMotion")}
          />
        </Row>
        <Row
          label={t("voicy.style.focus.shortSettings")}
          hint={t("voicy.style.focus.shortSettingsHint")}
        >
          <Switch
            checked={config.focus_short_settings}
            disabled={!config.focus_mode}
            onChange={(v) => update({ focus_short_settings: v })}
            ariaLabel={t("voicy.style.focus.shortSettings")}
          />
        </Row>
      </Group>

      <Group title={t("voicy.style.recognition")}>
        <Row
          label={t("voicy.style.whisperBoost")}
          hint={t("voicy.style.whisperBoostHint")}
        >
          <Switch
            checked={config.whisper_boost}
            onChange={(v) => update({ whisper_boost: v })}
            ariaLabel={t("voicy.style.whisperBoost")}
          />
        </Row>
        <Row
          label={t("voicy.style.voiceFocus")}
          hint={
            voiceReset
              ? t("voicy.style.voiceFocusReset")
              : t("voicy.style.voiceFocusHint")
          }
        >
          <div className="flex items-center gap-2">
            {config.voice_focus && (
              <Button
                size="sm"
                variant="ghost"
                onClick={async () => {
                  await commands.voicyResetVoiceProfile();
                  setVoiceReset(true);
                }}
              >
                {t("voicy.style.voiceFocusRelearn")}
              </Button>
            )}
            <Switch
              checked={config.voice_focus}
              onChange={(v) => update({ voice_focus: v })}
              ariaLabel={t("voicy.style.voiceFocus")}
            />
          </div>
        </Row>
        <Row
          label={t("voicy.style.contextNames")}
          hint={t("voicy.style.contextNamesHint")}
        >
          <Switch
            checked={config.context_names}
            onChange={(v) => update({ context_names: v })}
            ariaLabel={t("voicy.style.contextNames")}
          />
        </Row>
      </Group>

      <Group title={t("voicy.style.cleanup")}>
        <Row
          label={t("voicy.style.smartCleanup")}
          hint={t("voicy.style.smartCleanupHint")}
        >
          <Switch
            checked={config.smart_cleanup}
            onChange={(v) => update({ smart_cleanup: v })}
            ariaLabel={t("voicy.style.smartCleanup")}
          />
        </Row>
        <Row label={t("voicy.style.polish")} hint={t("voicy.style.polishHint")}>
          <Switch
            checked={config.polish}
            disabled={!config.smart_cleanup}
            onChange={(v) => update({ polish: v })}
            ariaLabel={t("voicy.style.polish")}
          />
        </Row>
        <Row
          label={t("voicy.style.grammar")}
          hint={t(
            config.best_grammar
              ? "voicy.style.grammarBestHint"
              : "voicy.style.grammarFastHint",
          )}
        >
          <Segmented
            size="sm"
            ariaLabel={t("voicy.style.grammar")}
            options={[
              { value: "best", label: t("voicy.style.grammarBest") },
              { value: "fast", label: t("voicy.style.grammarFast") },
            ]}
            value={config.best_grammar ? "best" : "fast"}
            onChange={(v) => update({ best_grammar: v === "best" })}
          />
        </Row>
        <Row
          label={t("voicy.style.fillers")}
          hint={t("voicy.style.fillersHint")}
        >
          <Switch
            checked={config.remove_fillers}
            onChange={(v) => update({ remove_fillers: v })}
            ariaLabel={t("voicy.style.fillers")}
          />
        </Row>
        <Row
          label={t("voicy.style.voiceCommands")}
          hint={t("voicy.style.voiceCommandsHint")}
        >
          <Switch
            checked={config.voice_commands}
            onChange={(v) => update({ voice_commands: v })}
            ariaLabel={t("voicy.style.voiceCommands")}
          />
        </Row>
      </Group>

      <Group
        title={t("voicy.style.ai.title")}
        footer={t("voicy.style.ai.footer")}
      >
        <Row
          label={t("voicy.style.ai.engine")}
          hint={
            llm?.available
              ? t("voicy.style.ai.running", { count: llm.models.length })
              : t("voicy.style.ai.notRunning")
          }
        >
          <span
            className={`inline-flex items-center gap-[6px] text-[13px] font-medium ${llm?.available ? "text-text" : "text-ink-2"}`}
          >
            <span
              className={`size-[8px] rounded-[2px] ${llm?.available ? "bg-ok" : "bg-line-strong"}`}
            />
            {llm?.available ? t("voicy.style.ai.on") : t("voicy.style.ai.off")}
          </span>
        </Row>
        {llm?.available && (
          <>
            <Row
              label={t("voicy.style.ai.cleanupModel")}
              hint={t("voicy.style.ai.cleanupModelHint")}
            >
              <Dropdown
                options={modelOptions(llm.cleanup_model)}
                selectedValue={config.cleanup_model}
                onSelect={(v) => update({ cleanup_model: v })}
              />
            </Row>
            <Row
              label={t("voicy.style.ai.commandModel")}
              hint={t("voicy.style.ai.commandModelHint")}
            >
              <Dropdown
                options={modelOptions(llm.command_model)}
                selectedValue={config.command_model}
                onSelect={(v) => update({ command_model: v })}
              />
            </Row>
          </>
        )}
        {(!llm?.available || llm.suggested_model) && (
          <div className="px-4 py-3">
            <p className="text-[13px] leading-[19px] text-ink-2">
              {llm?.available
                ? t("voicy.style.ai.suggest")
                : t("voicy.style.ai.install")}
            </p>
            <div className="mt-2 flex items-center gap-2">
              <code className="flex-1 rounded-control bg-well px-3 py-[7px] font-mono text-[12.5px] text-text select-text">
                {pullCommand}
              </code>
              <IconButton
                label={t("home.copy")}
                onClick={() => copy("pull", pullCommand)}
              >
                {copied ? (
                  <Check size={15} strokeWidth={2.25} className="text-ok" />
                ) : (
                  <Copy size={14} strokeWidth={1.75} />
                )}
              </IconButton>
            </div>
          </div>
        )}
      </Group>
    </div>
  );
};

export default StylePage;
