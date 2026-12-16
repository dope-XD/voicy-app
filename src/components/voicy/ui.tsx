import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useVoicyStore } from "@/stores/voicyStore";

/** A titled inset-grouped card, like a section in macOS System Settings. */
export const Group: React.FC<{
  title?: string;
  footer?: React.ReactNode;
  children: React.ReactNode;
  className?: string;
}> = ({ title, footer, children, className = "" }) => (
  <section className={`w-full space-y-[6px] ${className}`}>
    {title && (
      <h2 className="px-4 text-[13px] font-semibold tracking-[-0.01em] text-ink-2">
        {title}
      </h2>
    )}
    <div className="rounded-[12px] bg-surface shadow-[var(--shadow-card)] divide-y divide-line overflow-hidden">
      {children}
    </div>
    {footer && (
      <p className="px-4 text-[12px] leading-[18px] text-ink-3">{footer}</p>
    )}
  </section>
);

/** One row: label (+ optional hint) on the left, control on the right. */
export const Row: React.FC<{
  label: React.ReactNode;
  hint?: React.ReactNode;
  children?: React.ReactNode;
}> = ({ label, hint, children }) => (
  <div className="flex items-center justify-between gap-6 min-h-[46px] px-4 py-[9px]">
    <div className="min-w-0">
      <div className="text-[13px] text-text">{label}</div>
      {hint && (
        <div className="mt-[1px] text-[12px] leading-[17px] text-ink-2">
          {hint}
        </div>
      )}
    </div>
    {children && <div className="shrink-0 flex items-center">{children}</div>}
  </div>
);

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
}

/** Apple-style segmented control; the thumb glides to the chosen segment. */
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
  const [thumb, setThumb] = useState<{ left: number; width: number } | null>(
    null,
  );
  const index = Math.max(
    0,
    options.findIndex((o) => o.value === value),
  );

  useLayoutEffect(() => {
    const el = refs.current[index];
    if (el) setThumb({ left: el.offsetLeft, width: el.offsetWidth });
  }, [index, options.length]);

  const h = size === "sm" ? "h-[26px]" : "h-[28px]";
  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      className={`relative inline-flex ${h} items-center rounded-[8px] bg-[color-mix(in_srgb,var(--color-text)_6%,transparent)] p-[2px]`}
    >
      {thumb && (
        <span
          aria-hidden
          className="absolute top-[2px] bottom-[2px] rounded-[6px] bg-surface shadow-[0_1px_2px_rgb(0_0_0/0.12),0_0_0_0.5px_rgb(0_0_0/0.06)] transition-[left,width] duration-[380ms] ease-[var(--ease-glide)] motion-reduce:transition-none"
          style={{ left: thumb.left, width: thumb.width }}
        />
      )}
      {options.map((o, i) => (
        <button
          key={o.value}
          ref={(el) => {
            refs.current[i] = el;
          }}
          type="button"
          role="radio"
          aria-checked={o.value === value}
          onClick={() => onChange(o.value)}
          className={`relative z-[1] h-full px-[11px] rounded-[6px] text-[12px] font-medium tracking-[-0.01em] cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/40 transition-colors duration-200 ${
            o.value === value ? "text-text" : "text-ink-2 hover:text-text"
          }`}
        >
          {o.label}
        </button>
      ))}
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

/** A small pill label: "Learned", "Yours", "Waiting". */
export const Tag: React.FC<{
  tone?: "neutral" | "accent" | "muted";
  children: React.ReactNode;
}> = ({ tone = "neutral", children }) => (
  <span
    className={`inline-flex h-[18px] items-center rounded-full px-[7px] text-[11px] font-medium ${
      tone === "accent"
        ? "bg-logo-primary/10 text-logo-primary"
        : tone === "muted"
          ? "bg-wash text-ink-3"
          : "bg-wash text-ink-2"
    }`}
  >
    {children}
  </span>
);

/** Centered empty state inside a card. */
export const Empty: React.FC<{ title: string; body: string }> = ({
  title,
  body,
}) => (
  <div className="px-6 py-9 text-center">
    <p className="text-[13px] font-medium text-text">{title}</p>
    <p className="mt-1 text-[12px] leading-[18px] text-ink-2 max-w-[340px] mx-auto">
      {body}
    </p>
  </div>
);
