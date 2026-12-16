import React from "react";

interface SettingsGroupProps {
  title?: string;
  description?: string;
  children: React.ReactNode;
}

export const SettingsGroup: React.FC<SettingsGroupProps> = ({
  title,
  description,
  children,
}) => {
  return (
    <section className="space-y-[6px]">
      {title && (
        <div className="px-4">
          <h2 className="text-[13px] font-semibold tracking-[-0.01em] text-ink-2">
            {title}
          </h2>
          {description && (
            <p className="text-[12px] leading-[18px] text-ink-3 mt-[2px]">
              {description}
            </p>
          )}
        </div>
      )}
      <div className="bg-surface rounded-[12px] shadow-[var(--shadow-card)] overflow-visible">
        <div className="divide-y divide-line">{children}</div>
      </div>
    </section>
  );
};
