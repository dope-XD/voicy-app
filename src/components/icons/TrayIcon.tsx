import { VoicyMark, type MarkStatus } from "../brand/VoicyMark";

type TrayIconState = "idle" | "recording" | "transcribing";

const STATUS: Record<TrayIconState, MarkStatus> = {
  idle: "idle",
  recording: "live",
  transcribing: "busy",
};

/** The tray icon as the tray shows it: the mark, its solid stroke the light. */
const TrayIcon = ({ state, size }: { state: TrayIconState; size: number }) => (
  <VoicyMark size={size} status={STATUS[state]} />
);

export default TrayIcon;
