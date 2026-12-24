import React from "react";
import { MARK, MARK_SMALL } from "./geometry";

export type MarkStatus = "idle" | "live" | "busy" | "attention";

interface VoicyMarkProps {
  size?: number;
  className?: string;
  /**
   * The solid stroke is Voicy's status light: ink at rest, orange while
   * recording, dimmed while transcribing, amber when something needs a look.
   */
  status?: MarkStatus;
  /** Orange stroke even at rest, as on the app icon. */
  accent?: boolean;
  title?: string;
}

const SOLID: Record<MarkStatus, string> = {
  idle: "currentColor",
  live: "var(--color-signal)",
  busy: "currentColor",
  attention: "var(--color-warning)",
};

/** The Voicy mark: thin lines of speech in, one solid stroke of text out. */
export const VoicyMark: React.FC<VoicyMarkProps> = ({
  size = 24,
  className = "",
  status = "idle",
  accent = false,
  title,
}) => {
  const cut = size <= 24 ? MARK_SMALL : MARK;
  return (
    <svg
      width={size}
      height={size}
      viewBox="6 6 88 88"
      className={className}
      role={title ? "img" : undefined}
      aria-hidden={title ? undefined : true}
      aria-label={title}
    >
      <path d={cut.lines} fill="currentColor" />
      <path
        d={cut.solid}
        fill={
          accent && status === "idle" ? "var(--color-signal)" : SOLID[status]
        }
        fillOpacity={status === "busy" ? 0.38 : 1}
      />
    </svg>
  );
};

export default VoicyMark;
