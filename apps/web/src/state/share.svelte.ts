import { has, t } from "../kit/i18n.svelte";
import { session } from "./session.svelte";

const BASE = __SHARE_URL__.replace(/\/$/, "");
const CODE_KEY = "tonightweplay:share";
const QUIET_MS = 2000;
const EVERY_MS = 60_000;
const BATCH = 16;

interface Remote {
  doc: string;
  have: string[];
}

class Refused extends Error {
  constructor(readonly reason: string) {
    super(reason);
  }
}

async function call<T>(method: string, path: string, sent: { bearer?: string; body?: object } = {}): Promise<T> {
  const headers: Record<string, string> = {};
  if (sent.bearer) headers.Authorization = `Bearer ${sent.bearer}`;
  if (sent.body) headers["Content-Type"] = "application/json";
  const response = await fetch(`${BASE}${path}`, { method, headers, body: sent.body && JSON.stringify(sent.body) });
  if (!response.ok) throw new Refused(String(response.status));
  return (await response.json()) as T;
}

function stored(): string {
  try {
    return localStorage.getItem(CODE_KEY) ?? "";
  } catch {
    return "";
  }
}

function word(error: unknown): string {
  const exact = error instanceof Refused ? `share.problem.${error.reason}` : "";
  return t(exact && has(exact) ? exact : "share.problem");
}

class Share {
  readonly available = BASE !== "";
  code = $state(stored());
  busy = $state(false);
  syncedAt = $state(0);
  problem = $state("");
  #timer = 0;
  #again = false;

  get link(): string {
    return `${location.origin}${location.pathname}#/join/${this.code}`;
  }

  #keep(code: string): void {
    this.code = code;
    try {
      if (code) localStorage.setItem(CODE_KEY, code);
      else localStorage.removeItem(CODE_KEY);
    } catch {
      return;
    }
  }

  async start(invite: string): Promise<boolean> {
    try {
      const { code } = await call<{ code: string }>("POST", "/shelves", { bearer: invite.trim() });
      this.#keep(code);
    } catch (error) {
      this.problem = word(error);
      return false;
    }
    return this.sync();
  }

  async join(code: string): Promise<boolean> {
    try {
      await call<Remote>("GET", `/shelves/${encodeURIComponent(code)}`);
      this.#keep(code);
    } catch (error) {
      this.problem = word(error);
      return false;
    }
    return this.sync();
  }

  leave(): void {
    clearTimeout(this.#timer);
    this.#keep("");
    this.problem = "";
    this.syncedAt = 0;
  }

  watch(): () => void {
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") void this.sync();
    }, EVERY_MS);
    return () => clearInterval(timer);
  }

  soon(): void {
    if (!this.available || !this.code) return;
    clearTimeout(this.#timer);
    this.#timer = window.setTimeout(() => void this.sync(), QUIET_MS);
  }

  async sync(): Promise<boolean> {
    if (!this.available || !this.code) return false;
    if (this.busy) {
      this.#again = true;
      return false;
    }
    this.busy = true;
    clearTimeout(this.#timer);
    const path = `/shelves/${encodeURIComponent(this.code)}`;
    try {
      const remote = await call<Remote>("GET", path);
      const plan = session.ask({ op: "sharePlan", remote: remote.doc });
      if (plan.fetch.some((tag) => !remote.have.includes(tag))) throw new Refused("pending");
      const fetched = await Promise.all(
        plan.fetch.map(async (tag) => {
          const { image } = await call<{ image: string }>("GET", `${path}/images/${tag.slice(1)}`);
          return [tag, image] as const;
        }),
      );
      const merged = session.absorb(
        { op: "shareMerge", remote: remote.doc, images: Object.fromEntries(fetched), have: remote.have },
        (answer) => answer.changed,
      );
      const have = merged.ahead ? (await call<Remote>("PUT", path, { body: { doc: merged.doc } })).have : remote.have;
      const upload = merged.upload.filter((entry) => !have.includes(entry.tag));
      for (let at = 0; at < upload.length; at += BATCH) {
        const images = Object.fromEntries(upload.slice(at, at + BATCH).map((entry) => [entry.tag, entry.image]));
        await call<Remote>("PUT", `${path}/images`, { body: { images } });
      }
      this.syncedAt = Date.now();
      this.problem = "";
      return true;
    } catch (error) {
      this.problem = word(error);
      return false;
    } finally {
      this.busy = false;
      if (this.#again) {
        this.#again = false;
        this.soon();
      }
    }
  }
}

export const share = new Share();
