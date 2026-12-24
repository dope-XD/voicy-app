import React from "react";

interface SettingsGroupProps {
  title?: string;
  description?: string;
  children: React.ReactNode;
}

/** A panel set into the case, with its name printed above it. */
export const SettingsGroup: React.FC<SettingsGroupProps> = ({
  title,
  description,
  children,
}) => (
  <section className="w-full space-y-2">
    {title && (
      <div className="px-1">
        <h2 className="text-[13px] font-semibold text-text">{title}</h2>
        {description && (
          <p className="mt-[2px] text-[12.5px] leading-[18px] text-ink-2">
            {description}
          </p>
        )}
      </div>
    )}
    <div className="divide-y divide-line overflow-visible rounded-panel bg-surface shadow-[var(--shadow-panel)]">
      {children}
    </div>
  </section>
);
