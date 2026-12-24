import React from "react";
import { Meter } from "../deck/Meter";

interface ProgressLineProps {
  /** 0–1 */
  value: number;
  /** Blink the next lamp while waiting. */
  busy?: boolean;
  /** Height and placement classes. */
  className?: string;
}

/** A decorative progress meter; put the accessible text beside it. */
export const ProgressLine: React.FC<ProgressLineProps> = ({
  value,
  busy = false,
  className = "h-[6px]",
}) => <Meter value={value} busy={busy} className={className} />;
