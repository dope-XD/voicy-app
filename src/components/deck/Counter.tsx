import React from "react";

/**
 * A tape counter: white digits on black drums, one window per digit. Digits
 * that change roll into place. `value` is already formatted; anything that
 * isn't a digit (":" or ",") sits between the drums.
 */
export const Counter: React.FC<{
  value: string;
  /** Leading zeros up to this many digits, dimmed, as on a deck. */
  digits?: number;
  size?: "sm" | "lg";
  className?: string;
}> = ({ value, digits = 0, size = "lg", className = "" }) => {
  const have = value.replace(/\D/g, "").length;
  const pad = "0".repeat(Math.max(0, digits - have));
  const cell =
    size === "lg"
      ? "h-[40px] w-[27px] text-[26px]"
      : "h-[20px] w-[14px] text-[13px]";
  return (
    <span
      dir="ltr"
      className={`inline-flex items-center rounded-chip bg-deck p-[3px] font-mono font-medium shadow-[var(--shadow-well)] ${className}`}
    >
      <span className="sr-only">{value}</span>
      <span aria-hidden="true" className="flex items-center gap-px">
        {[...(pad + value)].map((c, i, all) =>
          /\d/.test(c) ? (
            <span
              key={all.length - i}
              className={`relative grid place-items-center overflow-hidden rounded-[2px] bg-deck-2 leading-none ${cell} ${
                i < pad.length ? "text-deck-off" : "text-deck-ink"
              }`}
            >
              <span key={c} className="animate-roll">
                {c}
              </span>
            </span>
          ) : (
            <span key={all.length - i} className="px-[2px] text-deck-dim">
              {c}
            </span>
          ),
        )}
      </span>
    </span>
  );
};
