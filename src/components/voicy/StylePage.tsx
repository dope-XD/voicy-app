import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy } from "lucide-react";
import { commands, type LlmStatus, type Styles, type Tone } from "@/bindings";
import { Switch } from "../ui/Switch";
import { Dropdown } from "../ui/Dropdown";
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

const CATEGORIES: { key: keyof Styles; apps: string }[] = [
  { key: "personal", apps: "WhatsApp, Telegram, Discord, Signal" },
  { key: "work", apps: "Slack, Teams, Google Chat" },
  { key: "email", apps: "Gmail, Outlook, Mail" },
  { key: "other", apps: "" },
];

export const StylePage: React.FC = () => {
  const { t } = useTranslation();
  const { config, update } = useVoicyConfig();
  const [llm, setLlm] = useState<LlmStatus | null>(null);
  const [copied, setCopied] = useState(false);
  const [voiceReset, setVoiceReset] = useState(false);

  useEffect(() => {
    commands
      .voicyLlmStatus()
      .then(setLlm)
      .catch(() => setLlm(null));
  }, []);

  if (!config) return null;

  const toneOptions = [
    { value: "formal" as Tone, label: t("voicy.style.tones.formal") },
    { value: "casual" as Tone, label: t("voicy.style.tones.casual") },
    { value: "very_casual" as Tone, label: t("voicy.style.tones.veryCasual") },
  ];

  const setTone = (key: keyof Styles, tone: Tone) =>
    update({ styles: { ...config.styles, [key]: tone } });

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
        {CATEGORIES.map(({ key, apps }) => (
          <div key={key} className="px-4 py-3">
            <div className="flex items-center justify-between gap-6">
              <div className="min-w-0">
                <div className="text-[13px] text-text">
                  {t(`voicy.style.categories.${key}`)}
                </div>
                {apps && (
                  <div className="text-[12px] text-ink-3 truncate">{apps}</div>
                )}
              </div>
              <Segmented
                ariaLabel={t(`voicy.style.categories.${key}`)}
                options={toneOptions}
                value={config.styles[key]}
                onChange={(tone) => setTone(key, tone)}
              />
            </div>
            {/* Focus mode: the example is one more thing to read; skip it. */}
            {!config.focus_mode && (
              <p
                key={config.styles[key]}
                className="mt-2 rounded-[8px] bg-background px-3 py-[7px] text-[13px] text-ink-2 animate-fade"
              >
                {preview(config.styles[key])}
              </p>
            )}
          </div>
        ))}
      </Group>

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
              <button
                type="button"
                onClick={async () => {
                  await commands.voicyResetVoiceProfile();
                  setVoiceReset(true);
                }}
                className="rounded-[7px] px-2 py-[3px] text-[12px] text-ink-2 hover:bg-wash hover:text-text transition-colors cursor-pointer"
              >
                {t("voicy.style.voiceFocusRelearn")}
              </button>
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
            className={`inline-flex items-center gap-[6px] text-[12px] font-medium ${llm?.available ? "text-moss" : "text-ink-3"}`}
          >
            <span
              className={`size-[7px] rounded-full ${llm?.available ? "bg-moss" : "bg-ink-3"}`}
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
            <p className="text-[12px] leading-[18px] text-ink-2">
              {llm?.available
                ? t("voicy.style.ai.suggest")
                : t("voicy.style.ai.install")}
            </p>
            <div className="mt-2 flex items-center gap-2">
              <code className="flex-1 rounded-[7px] bg-background px-3 py-[6px] font-mono text-[12px] text-text select-text">
                {pullCommand}
              </code>
              <button
                type="button"
                onClick={async () => {
                  await navigator.clipboard.writeText(pullCommand);
                  setCopied(true);
                  setTimeout(() => setCopied(false), 1400);
                }}
                aria-label={t("home.copy")}
                className="size-[30px] inline-flex items-center justify-center rounded-[7px] text-ink-2 hover:bg-wash hover:text-text transition-colors cursor-pointer"
              >
                {copied ? (
                  <Check size={15} className="text-moss" />
                ) : (
                  <Copy size={14} strokeWidth={1.75} />
                )}
              </button>
            </div>
          </div>
        )}
      </Group>
    </div>
  );
};

export default StylePage;
