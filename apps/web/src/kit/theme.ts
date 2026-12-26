export interface ThemeLike {
  token: string;
  dark: boolean;
  colours: Record<string, string | undefined>;
}

const DARK = "(prefers-color-scheme: dark)";
let painted = new Set<string>();

function isTheme(value: unknown): value is ThemeLike {
  if (typeof value !== "object" || value === null) return false;
  const theme = value as Partial<ThemeLike>;
  return typeof theme.token === "string" && typeof theme.dark === "boolean" && typeof theme.colours === "object";
}

export function systemDark(): boolean {
  return matchMedia(DARK).matches;
}

export function onSystemChange(listener: () => void): void {
  matchMedia(DARK).addEventListener("change", listener);
}

export function paint(theme: ThemeLike, storageKey: string, chromeRole = "paper"): void {
  const root = document.documentElement;
  const next = new Set<string>();
  for (const [role, hex] of Object.entries(theme.colours)) {
    if (typeof hex !== "string") continue;
    root.style.setProperty(`--${role}`, hex);
    next.add(role);
  }
  for (const role of painted) if (!next.has(role)) root.style.removeProperty(`--${role}`);
  painted = next;
  root.style.colorScheme = theme.dark ? "dark" : "light";
  root.dataset.theme = theme.token;
  const chrome = theme.colours[chromeRole];
  if (chrome) {
    const metas = document.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]');
    for (const meta of metas) meta.content = chrome;
    if (metas.length === 0) {
      const meta = document.createElement("meta");
      meta.name = "theme-color";
      meta.content = chrome;
      document.head.append(meta);
    }
  }
  try {
    localStorage.setItem(storageKey, JSON.stringify(theme));
  } catch {
    return;
  }
}

export function repaint(storageKey: string): void {
  try {
    const cached: unknown = JSON.parse(localStorage.getItem(storageKey) ?? "null");
    if (isTheme(cached)) paint(cached, storageKey);
  } catch {
    return;
  }
}
