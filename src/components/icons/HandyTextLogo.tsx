import { WORDMARK } from "../brand/geometry";
import { VoicyWordmark } from "../brand/VoicyWordmark";

/** Voicy wordmark (kept under the old name so upstream call sites still work). */
const HandyTextLogo = ({
  width,
  height,
  className,
}: {
  width?: number;
  height?: number;
  className?: string;
}) => {
  const h = height ?? (width ? (width * WORDMARK.height) / WORDMARK.width : 20);
  return (
    <VoicyWordmark height={h} className={`text-text ${className ?? ""}`} />
  );
};

export default HandyTextLogo;
