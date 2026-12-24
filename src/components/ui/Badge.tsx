import React from "react";

interface BadgeProps {
  children: React.ReactNode;
  variant?: "primary" | "secondary";
  className?: string;
}

/** A printed label: outlined, or filled for the one that matters. */
const Badge: React.FC<BadgeProps> = ({
  children,
  variant = "primary",
  className = "",
}) => (
  <span
    className={`inline-flex h-[18px] items-center whitespace-nowrap rounded-chip border px-[6px] text-[11px] font-medium leading-none ${
      variant === "primary"
        ? "border-control bg-control text-control-ink"
        : "border-line-strong text-ink-2"
    } ${className}`}
  >
    {children}
  </span>
);

export default Badge;
