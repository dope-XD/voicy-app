import React from "react";

interface TextareaProps
  extends React.TextareaHTMLAttributes<HTMLTextAreaElement> {
  variant?: "default" | "compact";
}

export const Textarea: React.FC<TextareaProps> = ({
  className = "",
  variant = "default",
  ...props
}) => {
  const baseClasses =
    "px-3 py-2 text-[13px] leading-5 text-text placeholder:text-ink-3 bg-background border border-line-strong rounded-control text-start transition-[border-color,box-shadow] duration-200 hover:border-ink-3 focus:outline-none focus:border-focus focus:ring-1 focus:ring-focus resize-y";

  const variantClasses = {
    default: "px-3 py-2 min-h-[100px]",
    compact: "px-2 py-1 min-h-[80px]",
  };

  return (
    <textarea
      className={`${baseClasses} ${variantClasses[variant]} ${className}`}
      {...props}
    />
  );
};
