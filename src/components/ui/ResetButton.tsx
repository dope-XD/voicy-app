import React from "react";
import ResetIcon from "../icons/ResetIcon";

interface ResetButtonProps {
  onClick: () => void;
  disabled?: boolean;
  className?: string;
  ariaLabel?: string;
  children?: React.ReactNode;
}

export const ResetButton: React.FC<ResetButtonProps> = React.memo(
  ({ onClick, disabled = false, className = "", ariaLabel, children }) => (
    <button
      type="button"
      aria-label={ariaLabel}
      className={`grid size-[28px] shrink-0 place-items-center rounded-control outline-none transition-colors duration-100 focus-visible:outline-2 focus-visible:outline-focus [&_svg]:size-[15px] ${
        disabled
          ? "opacity-50 cursor-not-allowed text-ink-3"
          : "cursor-pointer text-ink-2 hover:bg-line hover:text-text active:translate-y-px"
      } ${className}`}
      onClick={onClick}
      disabled={disabled}
    >
      {children ?? <ResetIcon />}
    </button>
  ),
);
