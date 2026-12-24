import React from "react";
import { WORDMARK } from "./geometry";

interface VoicyWordmarkProps {
  /** Rendered height in px; width follows the wordmark's proportions. */
  height?: number;
  className?: string;
}

/** "voicy", as outlines, so it never waits for a font. */
export const VoicyWordmark: React.FC<VoicyWordmarkProps> = ({
  height = 20,
  className = "",
}) => (
  <svg
    width={(height * WORDMARK.width) / WORDMARK.height}
    height={height}
    viewBox={`0 0 ${WORDMARK.width} ${WORDMARK.height}`}
    className={className}
    role="img"
    aria-label="Voicy"
  >
    <path d={WORDMARK.path} fill="currentColor" />
  </svg>
);

export default VoicyWordmark;
