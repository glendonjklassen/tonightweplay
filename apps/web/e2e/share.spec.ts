import { expect, test, type APIRequestContext } from "@playwright/test";

const WORKER = "http://127.0.0.1:8787";
const ADMIN = { Authorization: "Bearer local-admin-key-for-tests-only-0000" };
const FORMAT = "tonightweplay-shelf-v1";
const BOX =
  "data:image/jpeg;base64,/9j/4AAQSkZJRgABAQEASABIAAD/2wBDAAMCAgICAgMCAgIDAwMDBAYEBAQEBAgGBgUGCQgKCgkICQkKDA8MCgsOCwkJDRENDg8QEBEQCgwSExIQEw8QEBD/yQALCAABAAEBAREA/8wABgAQEAX/2gAIAQEAAD8A0s8g/9k=";
const AZUL = "11111111-1111-4111-8111-111111111111";

test.describe.configure({ mode: "serial" });

const invites: string[] = [];

async function invite(request: APIRequestContext): Promise<string> {
  const minted = await request.post(`${WORKER}/invites`, { headers: ADMIN });
  expect(minted.status()).toBe(200);
  const key = ((await minted.json()) as { invite: string }).invite;
  invites.push(key);
  return key;
}

async function shelf(request: APIRequestContext, key: string): Promise<string> {
  const made = await request.post(`${WORKER}/shelves`, { headers: { Authorization: `Bearer ${key}` } });
  expect(made.status()).toBe(200);
  return ((await made.json()) as { code: string }).code;
}

const slim = (game: object): { data: { doc: string } } => ({ data: { doc: JSON.stringify({ format: FORMAT, games: [game] }) } });

test.afterEach(async ({ request }) => {
  for (const key of invites.splice(0)) {
    for (let done = false; !done; ) {
      const removed = await request.delete(`${WORKER}/invites/${key}`, { headers: ADMIN });
      ({ done } = (await removed.json()) as { done: boolean });
    }
  }
});

test("a shelf shared from one device is joined and kept alike on another", async ({ page, browser, baseURL, request }) => {
  const key = await invite(request);
  await page.goto("/#/settings");
  await page.getByLabel("Choose a backup file").setInputFiles({
    name: "shelf.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ format: FORMAT, games: [{ id: AZUL, name: "Azul", edited: 5, image: BOX }] })),
  });
  await page.getByRole("button", { name: "Merge into this shelf" }).click();
  await page.getByLabel("Invite key").fill(key);
  await page.getByRole("button", { name: "Share this shelf" }).click();
  await expect(page.getByRole("status")).toHaveText("Shelf shared");
  const link = await page.getByLabel("Link to this shelf", { exact: true }).inputValue();
  expect(link).toContain("#/join/");
  await expect(page.getByRole("img", { name: "QR code for the link to this shelf" })).toBeVisible();
  await expect(page.getByLabel("Read-only link")).toHaveValue(/#\/view\//);

  const context = await browser.newContext({ baseURL });
  const phone = await context.newPage();
  await phone.goto(link);
  await phone.getByRole("button", { name: "Join", exact: true }).click();
  await expect(phone.getByRole("status")).toHaveText("Shelf joined");
  const card = phone.getByRole("link", { name: /Azul/ });
  await expect(card).toBeVisible();
  await expect(card.locator("img")).toHaveAttribute("src", BOX);

  await phone.goto("/#/new");
  await phone.getByLabel("Name", { exact: true }).fill("Reef");
  await phone.getByRole("button", { name: "Save game" }).click();
  await expect(phone.getByRole("heading", { name: "Reef", level: 1 })).toBeVisible();
  await phone.goto("/#/settings");
  await expect(phone.getByText(/^Last synced at /)).toBeVisible();
  await phone.getByRole("button", { name: "Sync now" }).click();
  await expect(phone.getByRole("status")).toHaveText("Shelf synced");

  await page.getByRole("button", { name: "Sync now" }).click();
  await expect(page.getByRole("status")).toHaveText("Shelf synced");
  await page.goto("/#/");
  await expect(page.getByRole("link", { name: /Reef/ })).toBeVisible();
  await expect(page.getByText("2 of 2 games")).toBeVisible();
  await context.close();
});

test("a change made elsewhere arrives within a minute while the app is open", async ({ page, request }) => {
  const code = await shelf(request, await invite(request));
  await page.clock.install();
  await page.goto(`/#/join/${code}`);
  await page.getByRole("button", { name: "Join", exact: true }).click();
  await expect(page.getByRole("status")).toHaveText("Shelf joined");
  await page.goto("/#/");
  await page.clock.fastForward(10_000);
  await page.waitForLoadState("networkidle");

  const sent = await request.put(`${WORKER}/shelves/${code}`, slim({ id: AZUL, name: "Azul", edited: 5 }));
  expect(sent.status()).toBe(200);
  await page.clock.fastForward(30_000);
  await page.waitForLoadState("networkidle");
  await expect(page.getByRole("link", { name: /Azul/ })).toHaveCount(0);
  await page.clock.fastForward(31_000);
  await expect(page.getByRole("link", { name: /Azul/ })).toBeVisible();
});

test("a shelf is only made with an unused invite, and three at most", async ({ request }) => {
  const stranger = await request.post(`${WORKER}/shelves`, { headers: { Authorization: `Bearer ${"a".repeat(32)}` } });
  expect(stranger.status()).toBe(401);
  expect((await request.post(`${WORKER}/invites`)).status()).toBe(401);
  expect((await request.get(`${WORKER}/shelves/${"a".repeat(32)}`)).status()).toBe(404);

  const keys = [await invite(request), await invite(request), await invite(request), await invite(request)];
  for (const key of keys.slice(0, 3)) await shelf(request, key);
  const again = await request.post(`${WORKER}/shelves`, { headers: { Authorization: `Bearer ${keys[0]}` } });
  expect(again.status()).toBe(409);
  const fourth = await request.post(`${WORKER}/shelves`, { headers: { Authorization: `Bearer ${keys[3]}` } });
  expect(fourth.status()).toBe(403);
});

test("the worker stores only what a shelf is made of", async ({ request }) => {
  const code = await shelf(request, await invite(request));
  const at = `${WORKER}/shelves/${code}`;
  const tag = "#0123456789abcdef";

  const kept = await request.put(at, slim({ id: AZUL, name: "Azul", notes: "a long story", colour: "blue", edited: 5 }));
  expect(kept.status()).toBe(200);
  const stored = ((await (await request.get(at)).json()) as { doc: string }).doc;
  expect(stored).toContain('"name":"Azul"');
  expect(stored).not.toContain("a long story");
  expect(stored).not.toContain("colour");

  expect((await request.put(at, slim({ id: "azul", name: "Azul" }))).status()).toBe(422);
  expect((await request.put(at, slim({ id: AZUL, name: "A".repeat(81) }))).status()).toBe(422);
  expect((await request.put(at, slim({ id: AZUL, name: "Azul", image: BOX }))).status()).toBe(422);
  expect((await request.put(at, { data: { doc: '{"hello":"there"}' } })).status()).toBe(422);
  const nextWeek = Date.now() + 7 * 24 * 60 * 60 * 1000;
  expect((await request.put(at, slim({ id: AZUL, name: "Azul", edited: nextWeek }))).status()).toBe(422);
  expect((await request.put(`${at}/images`, { data: { images: { [tag]: "data:text/plain;base64,aGVsbG8=" } } })).status()).toBe(422);
  expect((await request.put(`${at}/images`, { data: { images: { [tag]: BOX } } })).status()).toBe(422);
  expect((await request.get(at, { headers: { Origin: "https://elsewhere.example" } })).status()).toBe(403);
});

test("a read-only link shows the shelf and cannot change it", async ({ page, request }) => {
  const code = await shelf(request, await invite(request));
  const at = `${WORKER}/shelves/${code}`;
  expect((await request.put(at, slim({ id: AZUL, name: "Azul", edited: 5 }))).status()).toBe(200);
  const { view } = (await (await request.post(`${at}/view`)).json()) as { view: string };
  expect(view).not.toBe(code);
  const changed = slim({ id: AZUL, name: "Changed", edited: 9 });
  expect((await request.put(`${WORKER}/views/${view}`, changed)).status()).toBe(404);
  expect((await request.put(`${WORKER}/shelves/${view}`, changed)).status()).toBe(404);
  expect((await request.get(`${WORKER}/shelves/${view}`)).status()).toBe(404);
  expect((await request.get(`${WORKER}/views/${code}`)).status()).toBe(404);

  await page.goto("/#/new");
  await page.getByLabel("Name", { exact: true }).fill("Reef");
  await page.getByRole("button", { name: "Save game" }).click();
  await expect(page.getByRole("heading", { name: "Reef", level: 1 })).toBeVisible();

  await page.goto(`/#/view/${view}`);
  await page.getByRole("button", { name: "View shelf" }).click();
  await expect(page.getByRole("status")).toHaveText("Viewing the shared shelf");
  await expect(page.getByRole("link", { name: /Azul/ })).toBeVisible();
  await expect(page.getByRole("link", { name: /Reef/ })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Add game" })).toHaveCount(0);
  await page.getByRole("link", { name: /Azul/ }).click();
  await expect(page.getByRole("heading", { name: "Azul", level: 1 })).toBeVisible();
  await expect(page.getByRole("button", { name: "Log a play" })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Edit" })).toHaveCount(0);
  await page.goto("/#/");
  await page.reload();
  await expect(page.getByRole("link", { name: /Azul/ })).toBeVisible();

  await page.getByRole("button", { name: "Stop viewing" }).click();
  await expect(page.getByRole("link", { name: /Reef/ })).toBeVisible();
  await expect(page.getByRole("link", { name: /Azul/ })).toHaveCount(0);
  const stored = ((await (await request.get(at)).json()) as { doc: string }).doc;
  expect(stored).toContain('"name":"Azul"');
  expect(stored).not.toContain("Reef");
});
