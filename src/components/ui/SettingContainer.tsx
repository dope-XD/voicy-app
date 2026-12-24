import React from "react";
import { InfoTooltip } from "./InfoTooltip";

interface SettingContainerProps {
  title: string;
  description: string;
  children: React.ReactNode;
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
  layout?: "horizontal" | "stacked";
  disabled?: boolean;
  tooltipPosition?: "top" | "bottom";
  /** Horizontal only: the control takes the row's free width, for content that fits itself to it. */
  grow?: boolean;
}

/** One setting: its name on the left, its control on the right (or below). */
export const SettingContainer: React.FC<SettingContainerProps> = ({
  title,
  description,
  children,
  descriptionMode = "tooltip",
  grouped = false,
  layout = "horizontal",
  disabled = false,
  tooltipPosition = "top",
  grow = false,
}) => {
  const stacked = layout === "stacked";
  const dim = disabled ? "opacity-70" : "";
  const name = (
    <h3 className={`text-[13.5px] font-medium leading-5 text-text ${dim}`}>
      {title}
    </h3>
  );

  const heading =
    descriptionMode === "tooltip" ? (
      <div className="flex items-center gap-[7px]">
        {name}
        <InfoTooltip
          text={description}
          placement={tooltipPosition === "bottom" ? "below" : "above"}
        />
      </div>
    ) : (
      <>
        {name}
        <p className={`text-[12.5px] leading-[18px] text-ink-2 ${dim}`}>
          {description}
        </p>
      </>
    );

  return (
    <div
      data-setting={title}
      className={`px-4 ${
        stacked
          ? "py-3"
          : "flex min-h-[50px] items-center justify-between gap-4 py-[9px]"
      } ${grouped ? "" : "rounded-panel bg-surface shadow-[var(--shadow-panel)]"}`}
    >
      <div className={stacked ? "mb-2" : `max-w-2/3 ${grow ? "shrink-0" : ""}`}>
        {heading}
      </div>
      <div
        className={
          stacked
            ? "w-full"
            : grow
              ? "relative flex min-w-0 flex-1 justify-end"
              : "relative"
        }
      >
        {children}
      </div>
    </div>
  );
};
