import React from "react";
import { Reel } from "../deck/Reel";

/** Waiting on the system. */
export const Spinner: React.FC<{ className?: string }> = ({
  className = "",
}) => <Reel size={14} className={`text-ink-2 ${className}`} />;
