import React from "react";
import { MARK } from "./geometry";

/** The app icon as UI: graphite squircle, paper V, ember dot. */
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
    <defs>
      <linearGradient id="voicy-tile" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stopColor="#2E2E33" />
        <stop offset="1" stopColor="#0C0C0E" />
      </linearGradient>
    </defs>
    <rect width="100" height="100" rx="22.5" fill="url(#voicy-tile)" />
    <rect
      x="0.4"
      y="0.4"
      width="99.2"
      height="99.2"
      rx="22.1"
      fill="none"
      stroke="#fff"
      strokeOpacity="0.1"
      strokeWidth="0.8"
    />
    <g transform="translate(15 15) scale(0.7)">
      <path
        d={MARK.vPath}
        fill="none"
        stroke="#F5F5F7"
        strokeWidth={MARK.stroke}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle
        cx={MARK.dot.cx}
        cy={MARK.dot.cy}
        r={MARK.dot.r}
        fill="#FF5B2E"
        className="voicy-dot voicy-dot-live"
      />
    </g>
  </svg>
);

export default VoicyAppTile;
