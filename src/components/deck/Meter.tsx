import React from "react";

/**
 * A segmented meter: progress, level or share, as a row of lamps. Decorative;
 * put the number beside it for everyone.
 */
export const Meter: React.FC<{
  /** 0 to 1 */
  value: number;
  segments?: number;
  /** The first unlit lamp blinks: something is on its way. */
  busy?: boolean;
  /** On the black deck, or set into a light panel. */
  tone?: "deck" | "panel";
  className?: string;
}> = ({
  value,
  segments = 28,
  busy = false,
  tone = "panel",
  className = "h-[8px]",
}) => {
  const lit = Math.round(Math.min(1, Math.max(0, value)) * segments);
  const on = tone === "deck" ? "bg-deck-ink" : "bg-control";
  const off = tone === "deck" ? "bg-deck-off" : "bg-line";
  return (
    <span aria-hidden="true" className={`flex w-full gap-[2px] ${className}`}>
      {Array.from({ length: segments }, (_, i) => (
        <i
          key={i}
          className={`h-full flex-1 rounded-[1px] ${i < lit ? on : off} ${
            busy && i === lit ? "animate-lamp" : ""
          }`}
        />
      ))}
    </span>
  );
};
