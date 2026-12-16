import React from "react";

interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {
  variant?: "default" | "compact";
}

export const Input: React.FC<InputProps> = ({
  className = "",
  variant = "default",
  disabled,
  ...props
}) => {
  const baseClasses =
    "text-[13px] text-text placeholder:text-ink-3 bg-surface border border-line rounded-[8px] text-start shadow-[inset_0_1px_1px_rgb(0_0_0/0.03)] transition-[border-color,box-shadow] duration-200";

  const interactiveClasses = disabled
    ? "opacity-50 cursor-not-allowed"
    : "hover:border-line-strong focus:outline-none focus:border-logo-primary/60 focus:ring-[3px] focus:ring-logo-primary/15";

  const variantClasses = {
    default: "h-[32px] px-3",
    compact: "h-[28px] px-[10px]",
  } as const;

  return (
    <input
      className={`${baseClasses} ${variantClasses[variant]} ${interactiveClasses} ${className}`}
      disabled={disabled}
      {...props}
    />
  );
};
