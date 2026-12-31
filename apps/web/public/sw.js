const CACHE = "tonightweplay-v1";
const MATCH = { ignoreVary: true };
const TIMEOUT_MS = 3500;

async function storeShell() {
  const cache = await caches.open(CACHE);
  const res = await fetch("./shell-manifest.json", { cache: "no-store" });
  if (!res.ok) return;
  const { files } = await res.json();
  await Promise.allSettled(["./", ...files.map((file) => `./${file}`)].map((url) => cache.add(url)));
}

self.addEventListener("install", (event) => {
  event.waitUntil(storeShell().catch(() => undefined));
  self.skipWaiting();
});

self.addEventListener("activate", (event) =>
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys()) if (key !== CACHE) await caches.delete(key);
      await self.clients.claim();
    })(),
  ),
);

async function cacheFirst(req) {
  const cache = await caches.open(CACHE);
  const hit = await cache.match(req, MATCH);
  if (hit) return hit;
  try {
    const res = await fetch(req);
    if (res.ok) cache.put(req, res.clone());
    return res;
  } catch {
    return Response.error();
  }
}

async function networkFirst(req) {
  try {
    const res = await Promise.race([
      fetch(req),
      new Promise((_, reject) => setTimeout(() => reject(new Error("sw-timeout")), TIMEOUT_MS)),
    ]);
    if (res.ok && !new URL(req.url).search) {
      const copy = res.clone();
      caches.open(CACHE).then((cache) => cache.put(req, copy));
    }
    return res;
  } catch {
    const hit = await caches.match(req, MATCH);
    if (hit) return hit;
    if (req.mode !== "navigate") return Response.error();
    return (
      (await caches.match(new URL("./", location.href).href, MATCH)) ??
      (await caches.match(new URL("./index.html", location.href).href, MATCH)) ??
      Response.error()
    );
  }
}

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== location.origin) return;
  event.respondWith(url.pathname.includes("/assets/") ? cacheFirst(req) : networkFirst(req));
});
