import React from "react";

type ModelStatus =
  | "ready"
  | "loading"
  | "downloading"
  | "verifying"
  | "error"
  | "unloaded"
  | "none";

interface ModelStatusButtonProps {
  status: ModelStatus;
  displayText: string;
  isDropdownOpen: boolean;
  /** Ready, and transcribing in the background. */
  busy?: boolean;
  onClick: () => void;
  className?: string;
}

const ModelStatusButton: React.FC<ModelStatusButtonProps> = ({
  status,
  displayText,
  isDropdownOpen,
  busy = false,
  onClick,
  className = "",
}) => {
  const getStatusColor = (status: ModelStatus): string => {
    switch (status) {
      case "ready":
        return busy ? "bg-ok animate-lamp-blink" : "bg-ok";
      case "loading":
        return "bg-warning animate-lamp-blink";
      case "downloading":
        return "bg-control animate-lamp-blink";
      case "verifying":
        return "bg-control animate-lamp-blink";
      case "error":
        return "bg-error";
      case "unloaded":
        return "bg-line-strong";
      case "none":
        return "bg-error";
      default:
        return "bg-line-strong";
    }
  };

  return (
    <button
      onClick={onClick}
      className={`flex cursor-pointer items-center gap-2 rounded-chip outline-none transition-colors duration-100 hover:text-text focus-visible:outline-2 focus-visible:outline-focus ${className}`}
      title={`Model status: ${displayText}`}
    >
      <div className={`size-[8px] rounded-[2px] ${getStatusColor(status)}`} />
      <span className="max-w-44 truncate">{displayText}</span>
      <svg
        className={`w-3 h-3 transition-transform ${isDropdownOpen ? "rotate-180" : ""}`}
        fill="none"
        stroke="currentColor"
        viewBox="0 0 24 24"
      >
        <path
          strokeLinecap="round"
          strokeLinejoin="round"
          strokeWidth={2}
          d="M19 9l-7 7-7-7"
        />
      </svg>
    </button>
  );
};

export default ModelStatusButton;
