import { Engine, EngineError, loadEngine, type Answers, type Ask, type Op } from "../engine/engine";
import type { ThemeList, Vocab, WireLanguage, WireTheme } from "../engine/wire.generated";
import { openStore } from "../kit/idb";
import { has, setCatalog, t } from "../kit/i18n.svelte";
import { onSystemChange, paint, systemDark } from "../kit/theme";

export const PALETTE_KEY = "tonightweplay:palette";
const THEME_KEY = "tonightweplay:theme";
const LANG_KEY = "tonightweplay:lang";
const SHELF_KEY = "shelf";
const TOAST_MS = 4000;

const home = openStore<string>("tonightweplay", "home");

const EMPTY_VOCAB: Vocab = { format: "", statuses: [], styles: [], likings: [], occasions: [], sorts: [], reasons: [], classes: [] };

type Phase = "booting" | "ready" | "unreadable" | "failed";

function stored(key: string): string {
  try {
    return localStorage.getItem(key) ?? "";
  } catch {
    return "";
  }
}

function remember(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    return;
  }
}

function reasonOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function wordFault(error: unknown): string {
  if (!(error instanceof EngineError)) return reasonOf(error);
  const exact = `fault.${error.code}.${error.field}`;
  return t(has(exact) ? exact : `fault.${error.code}`);
}

class Session {
  phase = $state<Phase>("booting");
  problem = $state("");
  rev = $state(0);
  toast = $state("");
  vocab = $state.raw<Vocab>(EMPTY_VOCAB);
  languages = $state.raw<WireLanguage[]>([]);
  themes = $state.raw<ThemeList>({ system: "system", themes: [] });
  themeChoice = $state(stored(THEME_KEY) || "system");
  theme = $state.raw<WireTheme | null>(null);
  images = $derived(this.read({ op: "images" })?.images ?? {});
  unreadable = "";
  #engine: Engine | null = null;
  #saving: Promise<void> = Promise.resolve();
  #channel = "BroadcastChannel" in globalThis ? new BroadcastChannel("tonightweplay") : null;
  #toastTimer = 0;

  async boot(): Promise<void> {
    try {
      const [engine, doc] = await Promise.all([loadEngine(), home.get(SHELF_KEY)]);
      this.#engine = engine;
      const opened = engine.open(doc ?? "");
      if (!opened) {
        this.unreadable = doc ?? "";
        engine.open("");
      }
      this.themes = engine.call({ op: "themes" });
      this.#paint();
      onSystemChange(() => this.#paint());
      this.setLanguage(stored(LANG_KEY));
      this.phase = opened ? "ready" : "unreadable";
      this.#channel?.addEventListener("message", () => void this.#reload());
      void navigator.storage?.persist?.();
    } catch (error) {
      this.problem = reasonOf(error);
      this.phase = "failed";
    }
  }

  startEmpty(): void {
    this.phase = "ready";
  }

  setLanguage(chosen: string): void {
    if (!this.#engine) return;
    const catalog = this.#engine.call({ op: "catalog", chosen, device: navigator.language || "en" });
    setCatalog(catalog);
    this.languages = catalog.languages;
    this.vocab = this.#engine.call({ op: "vocab", lang: catalog.lang });
    if (chosen) remember(LANG_KEY, catalog.lang);
  }

  setTheme(choice: string): void {
    this.themeChoice = choice;
    remember(THEME_KEY, choice);
    this.#paint();
  }

  #paint(): void {
    if (!this.#engine) return;
    this.theme = this.#engine.call({ op: "theme", choice: this.themeChoice, systemDark: systemDark() });
    paint(this.theme, PALETTE_KEY);
  }

  read<K extends Op>(request: Ask<K>): Answers[K] | null {
    void this.rev;
    if (!this.#engine || this.phase !== "ready") return null;
    try {
      return this.#engine.call<K>(request);
    } catch (error) {
      if (error instanceof EngineError) return null;
      throw error;
    }
  }

  write<K extends Op>(request: Ask<K>): Answers[K] {
    if (!this.#engine) throw new Error("The engine is not running");
    const answer = this.#engine.call<K>(request);
    this.#persist();
    this.rev += 1;
    return answer;
  }

  ask<K extends Op>(request: Ask<K>): Answers[K] {
    if (!this.#engine) throw new Error("The engine is not running");
    return this.#engine.call<K>(request);
  }

  absorb<K extends Op>(request: Ask<K>, changed: (answer: Answers[K]) => boolean): Answers[K] {
    const answer = this.ask(request);
    if (changed(answer)) {
      this.#persist();
      this.rev += 1;
    }
    return answer;
  }

  #persist(): void {
    if (!this.#engine) return;
    const { doc } = this.#engine.call({ op: "export" });
    this.#saving = this.#saving
      .then(() => home.put(SHELF_KEY, doc))
      .then(
        () => this.#channel?.postMessage("changed"),
        (error: unknown) => this.say(t("save.failed", { reason: reasonOf(error) })),
      );
  }

  async #reload(): Promise<void> {
    const doc = await home.get(SHELF_KEY);
    if (this.#engine?.open(doc ?? "")) this.rev += 1;
  }

  say(text: string): void {
    this.toast = text;
    clearTimeout(this.#toastTimer);
    this.#toastTimer = window.setTimeout(() => (this.toast = ""), TOAST_MS);
  }
}

export const session = new Session();
