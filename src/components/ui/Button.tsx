import React from "react";

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?:
    | "primary"
    | "primary-soft"
    | "secondary"
    | "outline"
    | "warning"
    | "danger"
    | "danger-ghost"
    | "ghost";
  size?: "sm" | "md" | "lg";
}

export const Button: React.FC<ButtonProps> = ({
  children,
  className = "",
  variant = "primary",
  size = "md",
  ...props
}) => {
  const baseClasses =
    "inline-flex items-center justify-center gap-[6px] font-medium tracking-[-0.01em] rounded-[8px] border outline-none transition-[background-color,border-color,color,box-shadow,transform] duration-200 ease-[var(--ease-glide)] active:scale-[0.97] focus-visible:ring-2 focus-visible:ring-logo-primary/40 disabled:opacity-40 disabled:cursor-not-allowed disabled:active:scale-100 cursor-pointer";

  const variantClasses = {
    primary:
      "text-white bg-background-ui border-transparent shadow-[0_1px_2px_rgb(0_0_0/0.12)] hover:brightness-[1.06]",
    "primary-soft":
      "text-logo-primary bg-logo-primary/10 border-transparent hover:bg-logo-primary/15",
    secondary:
      "text-text bg-surface border-line shadow-[0_1px_1px_rgb(0_0_0/0.04)] hover:bg-wash",
    // For screens where secondary's grey fill reads as disabled (onboarding)
    outline: "text-text bg-surface border-line-strong hover:border-text",
    // Secondary's neutral resting look, but hover/focus use the semantic
    // --color-warning token (theme.css) instead of the pink accent — for
    // buttons sitting on warning surfaces like SecureInputWarning
    warning:
      "text-text bg-surface border-line hover:bg-warning-wash hover:border-warning",
    danger: "text-white bg-error border-transparent hover:brightness-[1.06]",
    "danger-ghost":
      "text-error border-transparent hover:bg-error-wash focus:bg-error-wash",
    ghost: "text-current border-transparent hover:bg-wash",
  };

  const sizeClasses = {
    sm: "h-[26px] px-[10px] text-[12px]",
    md: "h-[30px] px-[14px] text-[13px]",
    lg: "h-[38px] px-[18px] text-[14px]",
  };

  return (
    <button
      className={`${baseClasses} ${variantClasses[variant]} ${sizeClasses[size]} ${className}`}
      {...props}
    >
      {children}
    </button>
  );
};
