import React, { useEffect, useRef } from "react";
import { useVoicyStore } from "@/stores/voicyStore";

/** A panel set into the case: name printed above, notes below. */
export const Group: React.FC<{
  title?: string;
  footer?: React.ReactNode;
  children: React.ReactNode;
  className?: string;
}> = ({ title, footer, children, className = "" }) => (
  <section className={`w-full space-y-2 ${className}`}>
    {title && (
      <h2 className="px-1 text-[13px] font-semibold text-text">{title}</h2>
    )}
    <div className="divide-y divide-line overflow-hidden rounded-panel bg-surface shadow-[var(--shadow-panel)]">
      {children}
    </div>
    {footer && (
      <p className="px-1 text-[12.5px] leading-[18px] text-ink-2">{footer}</p>
    )}
  </section>
);

/** One row: label (+ optional hint) on the left, control on the right. */
export const Row: React.FC<{
  label: React.ReactNode;
  hint?: React.ReactNode;
  children?: React.ReactNode;
}> = ({ label, hint, children }) => (
  <div
    data-setting={typeof label === "string" ? label : undefined}
    className="flex min-h-[50px] items-center justify-between gap-6 px-4 py-[10px]"
  >
    <div className="min-w-0">
      <div className="text-[13.5px] font-medium leading-5 text-text">
        {label}
      </div>
      {hint && (
        <div className="mt-px text-[12.5px] leading-[18px] text-ink-2">
          {hint}
        </div>
      )}
    </div>
    {children && <div className="flex shrink-0 items-center">{children}</div>}
  </div>
);

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
}

/**
 * A bank of keys, like a tuner's preset buttons: the chosen one stays pressed
 * in. Arrow keys move between them.
 */
export function Segmented<T extends string>({
  options,
  value,
  onChange,
  ariaLabel,
  size = "md",
}: {
  options: SegmentOption<T>[];
  value: T;
  onChange: (value: T) => void;
  ariaLabel: string;
  size?: "sm" | "md";
}) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const index = Math.max(
    0,
    options.findIndex((o) => o.value === value),
  );
  const step = (event: React.KeyboardEvent, by: number) => {
    event.preventDefault();
    const next = (index + by + options.length) % options.length;
    onChange(options[next].value);
    refs.current[next]?.focus();
  };

  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      onKeyDown={(event) => {
        const rtl = document.documentElement.dir === "rtl" ? -1 : 1;
        if (event.key === "ArrowRight") step(event, rtl);
        else if (event.key === "ArrowLeft") step(event, -rtl);
        else if (event.key === "ArrowDown") step(event, 1);
        else if (event.key === "ArrowUp") step(event, -1);
      }}
      className={`inline-flex gap-px rounded-[7px] bg-well p-[3px] shadow-[var(--shadow-well)] ${size === "sm" ? "h-[32px]" : "h-[34px]"}`}
    >
      {options.map((o, i) => {
        const chosen = o.value === value;
        return (
          <button
            key={o.value}
            ref={(el) => {
              refs.current[i] = el;
            }}
            type="button"
            role="radio"
            aria-checked={chosen}
            tabIndex={i === index ? 0 : -1}
            onClick={() => onChange(o.value)}
            className={`h-full cursor-pointer whitespace-nowrap rounded-chip px-[11px] text-[12.5px] font-medium outline-none transition-colors duration-100 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-focus ${
              chosen
                ? "bg-control text-control-ink"
                : "text-ink-2 hover:bg-key hover:text-text"
            }`}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

/** Voicy's preferences, shared app-wide; every change is saved at once. */
export function useVoicyConfig() {
  const config = useVoicyStore((s) => s.config);
  const update = useVoicyStore((s) => s.update);
  const load = useVoicyStore((s) => s.load);
  useEffect(() => {
    if (!config) load();
  }, [config, load]);
  return { config, update };
}

/** A small printed label: "Learned", "Yours", "Waiting". */
export const Tag: React.FC<{
  tone?: "neutral" | "accent" | "muted";
  children: React.ReactNode;
}> = ({ tone = "neutral", children }) => (
  <span
    className={`inline-flex h-[18px] items-center whitespace-nowrap rounded-chip border px-[6px] text-[11px] font-medium leading-none ${
      tone === "accent"
        ? "border-control bg-control text-control-ink"
        : tone === "muted"
          ? "border-dashed border-line-strong text-ink-3"
          : "border-line-strong text-ink-2"
    }`}
  >
    {children}
  </span>
);

/** Centered empty state inside a panel. */
export const Empty: React.FC<{ title: string; body: string }> = ({
  title,
  body,
}) => (
  <div className="px-6 py-10 text-center">
    <p className="text-[14px] font-semibold text-text">{title}</p>
    <p className="mx-auto mt-1 max-w-[360px] text-[13px] leading-[19px] text-ink-2">
      {body}
    </p>
  </div>
);
