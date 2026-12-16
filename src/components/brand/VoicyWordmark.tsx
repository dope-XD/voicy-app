import React from "react";
import { WORDMARK } from "./geometry";

interface VoicyWordmarkProps {
  /** Rendered height in px; width follows the wordmark's proportions. */
  height?: number;
  className?: string;
}

/** "voicy" — monoline wordmark drawn with the mark's round stroke. */
export const VoicyWordmark: React.FC<VoicyWordmarkProps> = ({
  height = 20,
  className = "",
}) => {
  const width = (height * WORDMARK.width) / WORDMARK.height;
  return (
    <svg
      width={width}
      height={height}
      viewBox={`0 0 ${WORDMARK.width} ${WORDMARK.height}`}
      className={className}
      role="img"
      aria-label="Voicy"
    >
      <path
        d={WORDMARK.path}
        fill="none"
        stroke="currentColor"
        strokeWidth={WORDMARK.stroke}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle
        cx={WORDMARK.dot.cx}
        cy={WORDMARK.dot.cy}
        r={WORDMARK.dot.r}
        fill="currentColor"
      />
    </svg>
  );
};

export default VoicyWordmark;
