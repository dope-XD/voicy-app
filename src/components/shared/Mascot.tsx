import React from "react";
import { VoicyAppTile } from "../brand/VoicyAppTile";

interface MascotProps {
  /** Height in px. */
  size: number;
  /** Greet on arrival, or celebrate (re-key it to play again). */
  animation?: "wave" | "slap" | null;
}

/** Voicy's app tile, which springs in to greet and pops to celebrate. */
export const Mascot: React.FC<MascotProps> = ({ size, animation = null }) => (
  <span
    style={{ width: size, height: size }}
    className={`relative block select-none drop-shadow-[0_6px_14px_rgb(0_0_0/0.18)] ${
      animation === "wave"
        ? "animate-tile-in"
        : animation === "slap"
          ? "animate-tile-pop"
          : ""
    }`}
  >
    <VoicyAppTile className="absolute inset-0 size-full" />
  </span>
);
