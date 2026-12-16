import React from "react";
import { MARK } from "./geometry";

export type MarkStatus = "idle" | "live" | "busy" | "attention";

interface VoicyMarkProps {
  size?: number;
  className?: string;
  /**
   * The dot is Voicy's status light: ink at rest, ember while recording,
   * dimmed while transcribing, amber when something needs a look.
   */
  status?: MarkStatus;
  /** Ember dot even at rest, as on the app icon. */
  accent?: boolean;
  title?: string;
}

const DOT_FILL: Record<MarkStatus, string> = {
  idle: "currentColor",
  live: "var(--color-logo-primary)",
  busy: "currentColor",
  attention: "var(--color-warning)",
};

/** "V." — the Voicy mark. Inherits `color` for the V. */
export const VoicyMark: React.FC<VoicyMarkProps> = ({
  size = 24,
  className = "",
  status = "idle",
  accent = false,
  title,
}) => {
  const fill =
    accent && status === "idle"
      ? "var(--color-logo-primary)"
      : DOT_FILL[status];
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 100 100"
      className={className}
      role={title ? "img" : undefined}
      aria-hidden={title ? undefined : true}
      aria-label={title}
    >
      <path
        d={MARK.vPath}
        fill="none"
        stroke="currentColor"
        strokeWidth={MARK.stroke}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle
        cx={MARK.dot.cx}
        cy={MARK.dot.cy}
        r={MARK.dot.r}
        fill={fill}
        className={`voicy-dot voicy-dot-${status}`}
      />
    </svg>
  );
};

export default VoicyMark;
