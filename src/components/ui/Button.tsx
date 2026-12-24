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
  // Keys: raised, 2px of travel, orange only for the one main action.
  const baseClasses =
    "inline-flex items-center justify-center gap-[7px] whitespace-nowrap font-medium rounded-control outline-none focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-focus disabled:opacity-45 disabled:cursor-not-allowed cursor-pointer";
  const flat = "transition-colors duration-100";

  const variantClasses = {
    primary:
      "key key-signal text-signal-ink font-semibold hover:brightness-105",
    "primary-soft": `key text-text hover:brightness-[1.02]`,
    secondary: "key text-text hover:brightness-[1.02]",
    // For screens where secondary's grey fill reads as disabled (onboarding)
    outline: "key text-text hover:brightness-[1.02]",
    // Sits on warning surfaces like SecureInputWarning.
    warning: "key text-text hover:brightness-[1.02]",
    danger: `${flat} bg-error text-surface hover:brightness-110`,
    "danger-ghost": `${flat} text-error hover:bg-error-wash focus-visible:bg-error-wash`,
    ghost: `${flat} text-current hover:bg-line`,
  };

  const sizeClasses = {
    sm: "h-[28px] px-[11px] text-[12.5px]",
    md: "h-[32px] px-[14px] text-[13px]",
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
