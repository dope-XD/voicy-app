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
      {/* A slide switch: a square cap in a slot. On fills the slot with ink. */}
      <div className="relative w-[40px] h-[22px] rounded-[5px] bg-well shadow-[var(--shadow-well)] transition-colors duration-100 peer-checked:bg-control peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-focus peer-disabled:opacity-40 after:content-[''] after:absolute after:top-[3px] after:start-[3px] after:h-[16px] after:w-[17px] after:rounded-[3px] after:bg-[linear-gradient(90deg,transparent_7px,var(--color-line-strong)_7px_10px,transparent_10px)] after:bg-key after:shadow-[0_1px_1px_rgb(0_0_0/0.3)] after:transition-transform after:duration-100 after:ease-[var(--ease-glide)] peer-checked:after:translate-x-[17px] rtl:peer-checked:after:-translate-x-[17px]"></div>
    </label>
  );
};
