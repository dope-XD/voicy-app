import React from "react";

interface RadioProps {
  checked: boolean;
  className?: string;
}

/** Decorative radio mark; the surrounding row owns the role and click. */
export const Radio: React.FC<RadioProps> = ({ checked, className = "" }) => (
  <span
    aria-hidden="true"
    className={`grid size-[18px] shrink-0 place-items-center rounded-full border-[1.5px] ${
      checked ? "border-control" : "border-line-strong"
    } ${className}`}
  >
    {checked && <span className="size-[9px] rounded-full bg-control" />}
  </span>
);
