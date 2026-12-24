import React from "react";

/** A small printed word beside a name ("Recommended", "Old format"). */
export const Tag: React.FC<React.HTMLAttributes<HTMLSpanElement>> = ({
  className = "",
  ...props
}) => (
  <span
    className={`inline-flex h-[18px] shrink-0 items-center whitespace-nowrap rounded-chip border border-line-strong px-[6px] text-tag font-medium leading-none text-ink-2 ${className}`}
    {...props}
  />
);
