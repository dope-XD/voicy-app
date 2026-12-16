import { VoicyMark } from "../brand/VoicyMark";

/** Voicy mark (kept under the old name so upstream call sites still work). */
const HandyHand = ({
  width,
  height,
  className,
}: {
  width?: number | string;
  height?: number | string;
  size?: number | string;
  className?: string;
}) => {
  const size = Number(width ?? height ?? 24);
  return (
    <VoicyMark size={size} accent className={`text-text ${className ?? ""}`} />
  );
};

export default HandyHand;
