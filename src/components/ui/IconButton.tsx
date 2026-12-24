import React from "react";

/** A flat, square button that is only an icon; `label` names it. */
export const IconButton: React.FC<
  Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "aria-label"> & {
    label: string;
  }
> = ({ label, className = "", children, ...props }) => (
  <button
    type="button"
    aria-label={label}
    title={label}
    className={`inline-grid size-[30px] shrink-0 cursor-pointer place-items-center rounded-control text-ink-2 outline-none transition-colors duration-100 hover:bg-line hover:text-text active:translate-y-px focus-visible:outline-2 focus-visible:outline-focus disabled:cursor-not-allowed disabled:opacity-40 ${className}`}
    {...props}
  >
    {children}
  </button>
);
