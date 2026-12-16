import React from "react";

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  /** Names the switch for assistive tech when no visible label points at it. */
  ariaLabel?: string;
  /** The id of a visible label that names the switch. */
  ariaLabelledBy?: string;
}

/** The on/off switch on its own; ToggleSwitch puts it in a settings row. */
export const Switch: React.FC<SwitchProps> = ({
  checked,
  onChange,
  disabled = false,
  ariaLabel,
  ariaLabelledBy,
}) => {
  return (
    <label
      className={`flex items-center ${disabled ? "cursor-not-allowed" : "cursor-pointer"}`}
    >
      <input
        type="checkbox"
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy}
        value=""
        className="sr-only peer"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      {/* Apple proportions: 38x22 track, 18px knob, springy travel. */}
      <div className="switch-track relative w-[38px] h-[22px] rounded-full bg-[color-mix(in_srgb,var(--color-text)_16%,transparent)] transition-colors duration-300 ease-[var(--ease-glide)] peer-checked:bg-background-ui peer-focus-visible:ring-2 peer-focus-visible:ring-logo-primary/40 peer-focus-visible:ring-offset-2 peer-focus-visible:ring-offset-surface peer-disabled:opacity-40 after:content-[''] after:absolute after:top-[2px] after:start-[2px] after:size-[18px] after:rounded-full after:bg-white after:shadow-[0_1px_3px_rgb(0_0_0/0.22),0_0_0_0.5px_rgb(0_0_0/0.06)] after:transition-transform after:duration-300 after:ease-[var(--ease-spring)] peer-checked:after:translate-x-[16px] rtl:peer-checked:after:-translate-x-[16px]"></div>
    </label>
  );
};
