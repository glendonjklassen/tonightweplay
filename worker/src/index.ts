import { ask, CoreRefusal } from "./core";

interface Env {
  SHELVES: KVNamespace;
  LIMITER: RateLimit;
  ADMIN_KEY?: string;
  ALLOWED_ORIGINS: string;
  MOST_SHELVES: string;
}

interface Invite {
  created: number;
  shelf: string;
}

interface Shelf {
  doc: string;
}

const LARGEST_BODY = 2 * 1024 * 1024;
const IMAGE_BATCH = 16;
const SWEEP = 40;
const MOST_INVITES = 40;
const KEY_BYTES = 24;
const SHORTEST_ADMIN_KEY = 32;
const KEY = /^[A-Za-z0-9_-]{32}$/;
const TAG = /^#[0-9a-f]{16}$/;
const TAG_DIGITS = /^[0-9a-f]{16}$/;
const NAMED_TAG = /"image":"(#[0-9a-f]{16})"/g;
const SECURITY: Record<string, string> = {
  "Cache-Control": "no-store",
  "Content-Security-Policy": "default-src 'none'",
  "Referrer-Policy": "no-referrer",
  "X-Content-Type-Options": "nosniff",
  Vary: "Origin",
};

class Refusal extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    readonly field = "",
  ) {
    super(code);
  }
}

const inviteKey = (key: string): string => `invite:${key}`;
const shelfKey = (code: string): string => `shelf:${code}`;
const haveKey = (code: string): string => `have:${code}`;
const viewKey = (view: string): string => `view:${view}`;
const imagePrefix = (code: string): string => `image:${code}:`;
const imageKey = (code: string, tag: string): string => `${imagePrefix(code)}${tag.replace("#", "")}`;

function newKey(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(KEY_BYTES));
  return btoa(String.fromCharCode(...bytes))
    .replaceAll("+", "-")
    .replaceAll("/", "_");
}

function bearer(request: Request): string {
  const header = request.headers.get("Authorization") ?? "";
  return header.startsWith("Bearer ") ? header.slice(7).trim() : "";
}

async function digest(text: string): Promise<Uint8Array> {
  return new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
}

async function viewOf(code: string): Promise<string> {
  const bytes = (await digest(viewKey(code))).subarray(0, KEY_BYTES);
  return btoa(String.fromCharCode(...bytes))
    .replaceAll("+", "-")
    .replaceAll("/", "_");
}

async function requireAdmin(request: Request, env: Env): Promise<void> {
  const key = env.ADMIN_KEY ?? "";
  if (key.length < SHORTEST_ADMIN_KEY) throw new Refusal(503, "noAdminKey");
  const [given, wanted] = await Promise.all([digest(bearer(request)), digest(key)]);
  let different = 0;
  wanted.forEach((byte, at) => (different |= byte ^ (given[at] ?? 0)));
  if (different) throw new Refusal(401, "unauthorized");
}

function shelfCode(code: string | undefined): string {
  if (!code || !KEY.test(code)) throw new Refusal(404, "notFound");
  return code;
}

async function body<T>(request: Request): Promise<T> {
  if (Number(request.headers.get("Content-Length") ?? 0) > LARGEST_BODY) throw new Refusal(413, "tooLarge");
  const text = await request.text();
  if (text.length > LARGEST_BODY) throw new Refusal(413, "tooLarge");
  try {
    return JSON.parse(text) as T;
  } catch {
    throw new Refusal(400, "badRequest");
  }
}

async function readShelf(env: Env, code: string): Promise<Shelf> {
  const shelf = await env.SHELVES.get<Shelf>(shelfKey(code), "json");
  if (!shelf) throw new Refusal(404, "notFound");
  return shelf;
}

async function readHave(env: Env, code: string): Promise<string[]> {
  return (await env.SHELVES.get<string[]>(haveKey(code), "json")) ?? [];
}

async function mintInvite(env: Env): Promise<object> {
  const listed = await env.SHELVES.list({ prefix: inviteKey(""), limit: MOST_INVITES });
  if (listed.keys.length >= MOST_INVITES) throw new Refusal(403, "full");
  const invite = newKey();
  const record: Invite = { created: Date.now(), shelf: "" };
  await env.SHELVES.put(inviteKey(invite), JSON.stringify(record));
  return { invite };
}

async function listInvites(env: Env): Promise<object> {
  const listed = await env.SHELVES.list({ prefix: inviteKey(""), limit: MOST_INVITES });
  const invites = await Promise.all(
    listed.keys.map(async ({ name }) => {
      const record = await env.SHELVES.get<Invite>(name, "json");
      return { invite: name.slice(inviteKey("").length), created: record?.created ?? 0, used: !!record?.shelf };
    }),
  );
  return { invites };
}

async function removeInvite(env: Env, invite: string): Promise<object> {
  if (!KEY.test(invite)) throw new Refusal(404, "notFound");
  const record = await env.SHELVES.get<Invite>(inviteKey(invite), "json");
  if (!record) throw new Refusal(404, "notFound");
  if (record.shelf) {
    const images = await env.SHELVES.list({ prefix: imagePrefix(record.shelf), limit: SWEEP });
    await Promise.all(images.keys.map(({ name }) => env.SHELVES.delete(name)));
    if (!images.list_complete) return { done: false };
    await Promise.all([
      env.SHELVES.delete(viewKey(await viewOf(record.shelf))),
      env.SHELVES.delete(haveKey(record.shelf)),
      env.SHELVES.delete(shelfKey(record.shelf)),
    ]);
  }
  await env.SHELVES.delete(inviteKey(invite));
  return { done: true };
}

async function createShelf(request: Request, env: Env): Promise<object> {
  const invite = bearer(request);
  if (!KEY.test(invite)) throw new Refusal(401, "unauthorized");
  const record = await env.SHELVES.get<Invite>(inviteKey(invite), "json");
  if (!record) throw new Refusal(401, "unauthorized");
  if (record.shelf) throw new Refusal(409, "used");
  const most = Number.parseInt(env.MOST_SHELVES, 10) || 0;
  const shelves = await env.SHELVES.list({ prefix: shelfKey(""), limit: most + 1 });
  if (shelves.keys.length >= most) throw new Refusal(403, "full");
  const code = newKey();
  const empty: Shelf = { doc: "" };
  const used: Invite = { ...record, shelf: code };
  await env.SHELVES.put(shelfKey(code), JSON.stringify(empty));
  await env.SHELVES.put(inviteKey(invite), JSON.stringify(used));
  return { code };
}

async function getShelf(env: Env, code: string): Promise<object> {
  const [shelf, have] = await Promise.all([readShelf(env, code), readHave(env, code)]);
  return { doc: shelf.doc, have };
}

async function openView(env: Env, code: string): Promise<object> {
  await readShelf(env, code);
  const view = await viewOf(code);
  await env.SHELVES.put(viewKey(view), code);
  return { view };
}

async function viewedCode(env: Env, view: string | undefined): Promise<string> {
  const code = await env.SHELVES.get(viewKey(shelfCode(view)));
  if (code === null) throw new Refusal(404, "notFound");
  return code;
}

async function putShelf(request: Request, env: Env, code: string): Promise<object> {
  const { doc } = await body<{ doc?: unknown }>(request);
  if (typeof doc !== "string") throw new Refusal(400, "badRequest");
  const shelf = await readShelf(env, code);
  const stored = ask("shareStore", { stored: shelf.doc, incoming: doc, now: Date.now() });
  if (stored.changed) {
    const next: Shelf = { doc: stored.doc };
    await env.SHELVES.put(shelfKey(code), JSON.stringify(next));
  }
  const have = await readHave(env, code);
  return { changed: stored.changed, have: have.filter((tag) => stored.tags.includes(tag)) };
}

async function putImages(request: Request, env: Env, code: string): Promise<object> {
  const { images } = await body<{ images?: unknown }>(request);
  if (typeof images !== "object" || images === null) throw new Refusal(400, "badRequest");
  const entries = Object.entries(images as Record<string, unknown>);
  if (entries.length > IMAGE_BATCH) throw new Refusal(413, "tooLarge");
  const shelf = await readShelf(env, code);
  const named = new Set([...shelf.doc.matchAll(NAMED_TAG)].map((match) => match[1]));
  const kept: [string, string][] = entries.map(([tag, image]) => {
    if (typeof image !== "string" || !TAG.test(tag)) throw new Refusal(400, "badRequest");
    if (ask("shareImage", { image }).tag !== tag) throw new Refusal(422, "invalid", "image");
    if (!named.has(tag)) throw new Refusal(422, "invalid", "image");
    return [tag, image];
  });
  await Promise.all(kept.map(([tag, image]) => env.SHELVES.put(imageKey(code, tag), image)));
  const held = [...new Set([...(await readHave(env, code)), ...kept.map(([tag]) => tag)])].sort();
  const stale = held.filter((tag) => !named.has(tag)).slice(0, IMAGE_BATCH);
  await Promise.all(stale.map((tag) => env.SHELVES.delete(imageKey(code, tag))));
  const have = held.filter((tag) => !stale.includes(tag));
  await env.SHELVES.put(haveKey(code), JSON.stringify(have));
  return { have };
}

async function getImage(env: Env, code: string, digits: string | undefined): Promise<object> {
  if (!digits || !TAG_DIGITS.test(digits)) throw new Refusal(404, "notFound");
  const image = await env.SHELVES.get(imageKey(code, digits));
  if (image === null) throw new Refusal(404, "notFound");
  return { image };
}

async function route(request: Request, env: Env): Promise<object> {
  const [head, first, second, third, ...rest] = new URL(request.url).pathname.split("/").filter(Boolean);
  const method = request.method;
  if (rest.length) throw new Refusal(404, "notFound");
  if (head === "invites") {
    await requireAdmin(request, env);
    if (method === "POST" && !first) return mintInvite(env);
    if (method === "GET" && !first) return listInvites(env);
    if (method === "DELETE" && first && !second) return removeInvite(env, first);
  }
  if (head === "shelves") {
    if (method === "POST" && !first) return createShelf(request, env);
    const code = shelfCode(first);
    if (method === "GET" && !second) return getShelf(env, code);
    if (method === "PUT" && !second) return putShelf(request, env, code);
    if (method === "POST" && second === "view" && !third) return openView(env, code);
    if (method === "PUT" && second === "images" && !third) return putImages(request, env, code);
    if (method === "GET" && second === "images") return getImage(env, code, third);
  }
  if (head === "views" && method === "GET") {
    const code = await viewedCode(env, first);
    if (!second) return getShelf(env, code);
    if (second === "images") return getImage(env, code, third);
  }
  throw new Refusal(404, "notFound");
}

function refusal(error: unknown): Refusal {
  if (error instanceof Refusal) return error;
  if (error instanceof CoreRefusal) return new Refusal(422, error.code, error.field);
  console.error(error);
  return new Refusal(500, "failed");
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const origin = request.headers.get("Origin");
    const allowed = env.ALLOWED_ORIGINS.split(",").map((entry) => entry.trim());
    const headers = new Headers(SECURITY);
    if (origin && allowed.includes(origin)) {
      headers.set("Access-Control-Allow-Origin", origin);
      headers.set("Access-Control-Allow-Methods", "GET, PUT, POST, OPTIONS");
      headers.set("Access-Control-Allow-Headers", "Authorization, Content-Type");
      headers.set("Access-Control-Max-Age", "86400");
    }
    const answer = (status: number, value: object | null): Response =>
      value === null ? new Response(null, { status, headers }) : Response.json(value, { status, headers });
    if (origin && !allowed.includes(origin)) return answer(403, { error: { code: "forbidden", field: "" } });
    if (request.method === "OPTIONS") return answer(204, null);
    const caller = request.headers.get("CF-Connecting-IP") ?? "unknown";
    if (!(await env.LIMITER.limit({ key: caller })).success) return answer(429, { error: { code: "slowDown", field: "" } });
    try {
      return answer(200, await route(request, env));
    } catch (error) {
      const { status, code, field } = refusal(error);
      return answer(status, { error: { code, field } });
    }
  },
};
