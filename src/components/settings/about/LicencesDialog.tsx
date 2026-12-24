import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ChevronDown, Search } from "lucide-react";
import { Reel } from "@/components/deck";
import { Dialog } from "../../ui/Dialog";
import { TextLink } from "../../ui/TextLink";

interface Item {
  name: string;
  version: string;
  licence: string;
  text: number;
  url?: string;
}
interface Licences {
  items: Item[];
  texts: string[];
}

/**
 * Everything Voicy ships, each with its licence. The list is built by
 * scripts/build-licences.ts and only loaded when this opens.
 */
export const LicencesDialog: React.FC<{
  open: boolean;
  onOpenChange: (open: boolean) => void;
}> = ({ open, onOpenChange }) => {
  const { t } = useTranslation();
  const [data, setData] = useState<Licences | null>(null);
  const [query, setQuery] = useState("");
  const [shown, setShown] = useState<string | null>(null);
  const search = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!open || data) return;
    import("@/assets/licences.json").then((m) =>
      setData(m.default as Licences),
    );
  }, [open, data]);

  const items = useMemo(() => {
    const q = query.trim().toLowerCase();
    return (data?.items ?? []).filter((i) =>
      `${i.name} ${i.licence}`.toLowerCase().includes(q),
    );
  }, [data, query]);

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={t("settings.about.licences.title")}
      description={t("settings.about.licences.description")}
      closeLabel={t("common.close")}
      initialFocusRef={search as React.RefObject<HTMLElement>}
      className="h-[520px] !max-w-[620px]"
      contentClassName="flex-1 !p-0"
      contentFades={false}
    >
      <label className="sticky top-0 z-[1] flex h-11 cursor-text items-center gap-2.5 border-b border-line bg-surface px-4">
        <Search size={15} aria-hidden="true" className="shrink-0 text-ink-2" />
        <input
          ref={search}
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t("settings.about.licences.search")}
          aria-label={t("settings.about.licences.search")}
          className="h-full min-w-0 flex-1 bg-transparent text-[14px] outline-none placeholder:text-ink-3 [&::-webkit-search-cancel-button]:appearance-none"
        />
        {data && (
          <span className="font-mono text-[12.5px] tabular-nums text-ink-2">
            {items.length}
          </span>
        )}
      </label>
      {!data && (
        <div className="grid place-items-center py-16 text-ink-2">
          <Reel size={28} />
        </div>
      )}
      <ul className="py-1">
        {items.map((i) => {
          const id = `${i.name}@${i.version}`;
          const on = shown === id;
          return (
            // Rows off screen aren't laid out: there are about a thousand.
            <li
              key={id}
              className="[contain-intrinsic-size:auto_36px] [content-visibility:auto]"
            >
              <button
                type="button"
                aria-expanded={on}
                onClick={() => setShown(on ? null : id)}
                className="flex h-9 w-full cursor-pointer items-center gap-2.5 px-4 text-start text-[13.5px] outline-none hover:bg-wash focus-visible:bg-wash"
              >
                <span className="min-w-0 truncate font-medium text-text">
                  {i.name}
                </span>
                <span className="font-mono text-[12px] text-ink-2">
                  {i.version}
                </span>
                <span className="ms-auto min-w-0 truncate text-[12.5px] text-ink-2">
                  {i.licence}
                </span>
                <ChevronDown
                  size={14}
                  aria-hidden="true"
                  className={`shrink-0 text-ink-2 ${on ? "rotate-180" : ""}`}
                />
              </button>
              {on && (
                <div
                  dir="ltr"
                  className="mx-4 mb-3 mt-1 select-text whitespace-pre-wrap break-words rounded-control bg-well p-3 text-start font-mono text-[12px] leading-[18px] text-ink-2 shadow-[var(--shadow-well)]"
                >
                  {i.text >= 0
                    ? data?.texts[i.text]
                    : i.url && (
                        <TextLink onClick={() => openUrl(i.url!)}>
                          {i.url}
                        </TextLink>
                      )}
                </div>
              )}
            </li>
          );
        })}
      </ul>
    </Dialog>
  );
};
