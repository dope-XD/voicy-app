import { useCallback, useEffect, useRef, useState } from "react";

/** Copies text and says which `key` was copied, for a moment. */
export function useCopy<K extends string | number = string>() {
  const [copied, setCopied] = useState<K | null>(null);
  const timer = useRef<number>();
  useEffect(() => () => window.clearTimeout(timer.current), []);
  const copy = useCallback(async (key: K, text: string) => {
    await navigator.clipboard.writeText(text);
    setCopied(key);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCopied(null), 1400);
  }, []);
  return { copied, copy };
}
