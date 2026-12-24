import React from "react";
import { MARK } from "./geometry";

/** The app icon as UI: the mark on a tape deck's black faceplate. */
export const VoicyAppTile: React.FC<{ className?: string; size?: number }> = ({
  className = "",
  size,
}) => (
  <svg
    viewBox="0 0 100 100"
    width={size}
    height={size}
    className={className}
    aria-hidden="true"
  >
    <rect width="100" height="100" rx="19" fill="var(--color-deck)" />
    <rect
      x="0.5"
      y="0.5"
      width="99"
      height="99"
      rx="18.5"
      fill="none"
      stroke="var(--color-deck-line)"
    />
    <g transform="translate(10 10) scale(0.8)">
      <path d={MARK.lines} fill="var(--color-deck-ink)" />
      <path d={MARK.solid} fill="var(--color-deck-signal)" />
    </g>
  </svg>
);

export default VoicyAppTile;
