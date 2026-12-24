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
    "text-[13px] text-text placeholder:text-ink-3 bg-background border border-line-strong rounded-control text-start shadow-[inset_0_1px_2px_rgb(0_0_0/0.08)] transition-[border-color,box-shadow] duration-200";

  const interactiveClasses = disabled
    ? "opacity-50 cursor-not-allowed"
    : "hover:border-ink-3 focus:outline-none focus:border-focus focus:ring-1 focus:ring-focus";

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
