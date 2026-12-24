import React from "react";

const SEGMENTS = 9;

/**
 * Words per day for the last seven days, drawn like a graphic equalizer:
 * lamps lit from the bottom, tallest day full. A day with any words lights at
 * least one lamp.
 */
export const WeekMeter: React.FC<{
  days: { label: string; long: string; words: number }[];
  /** Words for a day, in the reader's language. */
  describe: (words: number) => string;
}> = ({ days, describe }) => {
  const max = Math.max(1, ...days.map((d) => d.words));
  return (
    <ul className="flex items-end gap-[9px]">
      {days.map((day, i) => {
        const lit =
          day.words === 0
            ? 0
            : Math.max(1, Math.round((day.words / max) * SEGMENTS));
        const today = i === days.length - 1;
        return (
          <li key={day.long} title={`${day.long}: ${describe(day.words)}`}>
            <span className="sr-only">
              {day.long}: {describe(day.words)}
            </span>
            <span aria-hidden="true" className="flex flex-col items-center">
              <span className="flex flex-col-reverse gap-[2px]">
                {Array.from({ length: SEGMENTS }, (_, s) => (
                  <i
                    key={s}
                    className={`block h-[5px] w-[20px] rounded-[1px] transition-colors duration-100 ${
                      s < lit ? "bg-deck-ink" : "bg-deck-off/60"
                    }`}
                    style={{ transitionDelay: `${s * 18}ms` }}
                  />
                ))}
              </span>
              <span
                className={`mt-[7px] text-[11px] leading-none ${
                  today ? "font-semibold text-deck-ink" : "text-deck-dim"
                }`}
              >
                {day.label}
              </span>
            </span>
          </li>
        );
      })}
    </ul>
  );
};
