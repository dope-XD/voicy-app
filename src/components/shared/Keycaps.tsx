import React from "react";
import {
  bindingKeys,
  isOnlyModifiers,
  keycapLabel,
  keycapLabels,
  type OSType,
} from "@/lib/utils/keyboard";

interface KeycapsProps {
  /** The binding to draw, e.g. "option+space". */
  binding: string;
  osType: OSType;
  /** xs: in a list; sm: standalone; lg: the one to press; screen: Demo's
   *  drawn screen; line: inline in body text. */
  size?: "xs" | "sm" | "lg" | "screen" | "line";
  /** Draw every key as held down. */
  pressed?: boolean;
  /** A combination still being captured: dashed, no drop. */
  partial?: boolean;
  /** Raise the keys on hover/focus of a parent `group/keycaps` control. */
  lift?: boolean;
  className?: string;
}

const SIZES = {
  xs: "h-[21px] min-w-[21px] px-[6px] rounded-chip text-[11.5px]",
  lg: "h-[40px] min-w-[40px] px-[13px] rounded-control text-[15px]",
  sm: "h-[30px] min-w-[30px] px-[9px] rounded-control text-small",
  screen: "h-[24px] min-w-[24px] px-[7px] rounded-chip text-[11px]",
  line: "h-[25px] min-w-[25px] px-[7px] rounded-chip text-[13px]",
};

/** A shortcut binding drawn as physical keycaps. */
export const Keycaps: React.FC<KeycapsProps> = ({
  binding,
  osType,
  size = "sm",
  pressed = false,
  partial = false,
  lift = false,
  className = "",
}) => {
  const labels = keycapLabels(binding, osType);
  // Physical keys: a raised cap on a darker lower edge that it sinks onto.
  const state = pressed
    ? "translate-y-[2px] bg-control text-control-ink shadow-[var(--shadow-key-down)]"
    : partial
      ? "translate-y-[2px] border border-dashed border-line-strong text-ink-2"
      : `bg-key text-text shadow-[var(--shadow-key)] ${
          lift
            ? "group-hover/keycaps:-translate-y-px group-focus-visible/keycaps:-translate-y-px"
            : ""
        }`;

  return (
    <span
      className={`inline-flex items-center gap-[7px] align-middle ${className}`}
      role="img"
      aria-label={keycapLabel(binding, osType)}
    >
      {labels.map((label, i) => (
        <span
          key={i}
          aria-hidden="true"
          className={`relative inline-flex items-center justify-center font-ui font-medium leading-none select-none transition-[transform,box-shadow] duration-[60ms] ease-linear ${SIZES[size]} ${state}`}
        >
          {label}
        </span>
      ))}
    </span>
  );
};

const SLOT_SIZES = {
  sm: "h-[30px] min-w-[88px] px-[9px] rounded-control text-small",
  line: "h-[25px] min-w-[64px] px-[8px] rounded-chip text-[13px]",
};

/** Placeholder key shown while a shortcut is being captured. */
export const KeySlot: React.FC<
  React.HTMLAttributes<HTMLSpanElement> & { size?: "sm" | "line" }
> = ({ size = "sm", className = "", children, ...rest }) => (
  <span
    aria-hidden={children ? undefined : true}
    {...rest}
    className={`inline-flex translate-y-[3px] items-center justify-center whitespace-nowrap border border-dashed border-text font-display font-semibold leading-none text-ink-2 animate-key-slot motion-reduce:animate-none ${SLOT_SIZES[size]} ${className}`}
  >
    {children}
  </span>
);

/** The instruction while capturing: modifiers alone still need a key. */
export const captureHintKey = (partial: string) =>
  isOnlyModifiers(bindingKeys(partial))
    ? "onboarding.demo.addKey"
    : "onboarding.demo.pressKeys";

/** While capturing: the keys pressed so far, dashed, or an empty slot before any. */
export const CapturedKeys: React.FC<{
  partial: string;
  osType: OSType;
  size?: "sm" | "line";
  /** On the keys and the slot alike. */
  className?: string;
  keysClassName?: string;
  slotClassName?: string;
  /** Words in the empty slot, announced. */
  slotLabel?: string;
}> = ({
  partial,
  osType,
  size = "sm",
  className = "",
  keysClassName = "",
  slotClassName = "",
  slotLabel,
}) =>
  bindingKeys(partial).length ? (
    <Keycaps
      binding={partial}
      osType={osType}
      size={size}
      partial
      className={`${className} ${keysClassName}`}
    />
  ) : (
    <KeySlot
      size={size}
      role={slotLabel ? "status" : undefined}
      className={`${className} ${slotClassName}`}
    >
      {slotLabel}
    </KeySlot>
  );
