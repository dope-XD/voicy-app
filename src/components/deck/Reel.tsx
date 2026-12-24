import React from "react";

/** A turning tape reel: Voicy is working. */
export const Reel: React.FC<{ size?: number; className?: string }> = ({
  size = 14,
  className = "",
}) => (
  <svg
    viewBox="0 0 20 20"
    width={size}
    height={size}
    aria-hidden="true"
    className={`shrink-0 animate-reel ${className}`}
  >
    <circle
      cx="10"
      cy="10"
      r="8.6"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
    />
    {[0, 120, 240].map((a) => (
      <rect
        key={a}
        x="8.9"
        y="3.6"
        width="2.2"
        height="4.4"
        rx="0.6"
        fill="currentColor"
        transform={`rotate(${a} 10 10)`}
      />
    ))}
  </svg>
);
