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
  reader = $state("");
  #timer = 0;
  #again = false;

  get link(): string {
    return `${location.origin}${location.pathname}#/join/${this.code}`;
  }

  get readLink(): string {
    return this.reader ? `${location.origin}${location.pathname}#/view/${this.reader}` : "";
  }

  get #path(): string {
    if (session.viewCode) return `/views/${encodeURIComponent(session.viewCode)}`;
    return this.code ? `/shelves/${encodeURIComponent(this.code)}` : "";
  }

  async openReader(): Promise<void> {
    const code = this.code;
    if (!this.available || !code || this.reader) return;
    try {
      const { view } = await call<{ view: string }>("POST", `/shelves/${encodeURIComponent(code)}/view`);
      if (code === this.code) this.reader = view;
    } catch {
      return;
    }
  }

  async view(code: string): Promise<boolean> {
    try {
      await call<Remote>("GET", `/views/${encodeURIComponent(code)}`);
    } catch (error) {
      this.problem = word(error);
      return false;
    }
    await session.view(code);
    this.problem = "";
    this.syncedAt = 0;
    await this.sync();
    return true;
  }

  async stopViewing(): Promise<void> {
    await session.view("");
    this.problem = "";
    this.syncedAt = 0;
  }

  #keep(code: string): void {
    this.code = code;
    this.reader = "";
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
      await session.view("");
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
    if (!this.available || !this.#path) return;
    clearTimeout(this.#timer);
    this.#timer = window.setTimeout(() => void this.sync(), QUIET_MS);
  }

  async sync(): Promise<boolean> {
    const path = this.#path;
    const viewing = session.viewing;
    if (!this.available || !path) return false;
    if (this.busy) {
      this.#again = true;
      return false;
    }
    this.busy = true;
    clearTimeout(this.#timer);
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
      if (path !== this.#path) return false;
      const merged = session.absorb(
        { op: "shareMerge", remote: remote.doc, images: Object.fromEntries(fetched), have: remote.have },
        (answer) => answer.changed,
      );
      const send = !viewing && merged.ahead;
      const have = send ? (await call<Remote>("PUT", path, { body: { doc: merged.doc } })).have : remote.have;
      const upload = viewing ? [] : merged.upload.filter((entry) => !have.includes(entry.tag));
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
