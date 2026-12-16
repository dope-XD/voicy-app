import React from "react";
import { useTranslation } from "react-i18next";
import { Dropdown } from "../ui/Dropdown";
import { SettingContainer } from "../ui/SettingContainer";
import { useSettings } from "../../hooks/useSettings";
import type { HindiScript } from "@/bindings";

interface HindiScriptProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

/** Roman Hinglish (default) or Devanagari for spoken Hindi. */
export const HindiScriptSetting: React.FC<HindiScriptProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    // Each option shows a sample in its own script, so it reads at a glance.
    const options = [
      {
        value: "hinglish",
        label: `kal milte hain — ${t("settings.hindiScript.options.hinglish")}`,
      },
      {
        value: "devanagari",
        label: `कल मिलते हैं — ${t("settings.hindiScript.options.devanagari")}`,
      },
    ];

    const selected = (getSetting("hindi_script") || "hinglish") as HindiScript;

    return (
      <SettingContainer
        title={t("settings.hindiScript.title")}
        description={t("settings.hindiScript.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      >
        <Dropdown
          options={options}
          selectedValue={selected}
          onSelect={(value) =>
            updateSetting("hindi_script", value as HindiScript)
          }
          disabled={isUpdating("hindi_script")}
        />
      </SettingContainer>
    );
  },
);
