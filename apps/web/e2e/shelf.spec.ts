import { expect, test, type Page } from "@playwright/test";

async function addGame(page: Page, name: string, fill: (page: Page) => Promise<void> = async () => {}): Promise<void> {
  await page.goto("/#/new");
  await page.getByLabel("Name", { exact: true }).fill(name);
  await fill(page);
  await page.getByRole("button", { name: "Save game" }).click();
  await expect(page.getByRole("heading", { name, level: 1 })).toBeVisible();
}

test("a game added to the shelf is still there after a reload", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Your shelf is empty" })).toBeVisible();
  await addGame(page, "Azul", async (form) => {
    await form.getByLabel("Fewest players").fill("2");
    await form.getByLabel("Most players").fill("4");
    await form.getByLabel("Subcategories").fill("Tile drafting");
    await form.getByRole("button", { name: "5/5" }).click();
    await form.getByRole("button", { name: "Filler" }).click();
  });
  await page.goto("/");
  await page.reload();
  const card = page.getByRole("link", { name: /Azul/ });
  await expect(card).toContainText("2–4 players");
  await expect(card).toContainText("Our rating 5/5");
  await expect(page.getByText("1 of 1 games")).toBeVisible();
});

test("a game with no name is refused in words", async ({ page }) => {
  await page.goto("/#/new");
  await page.getByLabel("Name", { exact: true }).fill("   ");
  await page.getByRole("button", { name: "Save game" }).click();
  await expect(page.getByRole("alert")).toHaveText("Enter a name.");
});

test("a logged play is counted", async ({ page }) => {
  await addGame(page, "Cascadia");
  await page.getByRole("button", { name: "Log a play" }).click();
  await page.getByRole("button", { name: "Log a play" }).click();
  await expect(page.getByRole("heading", { name: "Plays · 2 plays" })).toBeVisible();
  await page.waitForFunction(
    () =>
      new Promise<boolean>((resolve) => {
        const opening = indexedDB.open("tonightweplay");
        opening.onerror = () => resolve(false);
        opening.onsuccess = () => {
          const db = opening.result;
          const reading = db.transaction("home").objectStore("home").get("shelf");
          reading.onerror = () => resolve(false);
          reading.onsuccess = () => {
            db.close();
            const doc: unknown = reading.result;
            resolve(typeof doc === "string" && (JSON.parse(doc) as { plays: unknown[] }).plays.length === 2);
          };
        };
      }),
  );
  await page.reload();
  await expect(page.getByRole("heading", { name: "Plays · 2 plays" })).toBeVisible();
  await page.getByRole("button", { name: /^Remove the play on / }).first().click();
  await expect(page.getByRole("heading", { name: "Plays · 1 play" })).toBeVisible();
});

test("tonight offers only what fits", async ({ page }) => {
  await addGame(page, "Codenames", async (form) => {
    await form.getByLabel("Fewest players").fill("4");
    await form.getByLabel("Most players").fill("8");
  });
  await addGame(page, "Patchwork", async (form) => {
    await form.getByLabel("Fewest players").fill("2");
    await form.getByLabel("Most players").fill("2");
  });
  await page.goto("/");
  await page.getByLabel("Sort").selectOption("fit");
  await page.locator(".filters select").first().selectOption("2");
  await expect(page.getByRole("link", { name: /Patchwork/ })).toBeVisible();
  await expect(page.getByRole("link", { name: /Patchwork/ })).toContainText("Never played");
  await expect(page.getByRole("link", { name: /Codenames/ })).toHaveCount(0);
  await page.locator(".filters select").first().selectOption("5");
  await expect(page.getByRole("link", { name: /Codenames/ })).toBeVisible();
  await expect(page.getByRole("link", { name: /Patchwork/ })).toHaveCount(0);
});

test("the shelf opens sorted by BGG rating", async ({ page }) => {
  await addGame(page, "Azul", async (form) => {
    await form.getByLabel("BGG rating (0 to 10)").fill("7.7");
  });
  await addGame(page, "Brass", async (form) => {
    await form.getByLabel("BGG rating (0 to 10)").fill("8.6");
  });
  await addGame(page, "Aardvark");
  await page.goto("/");
  const cards = page.locator(".games a");
  await expect(cards).toHaveCount(3);
  await expect(cards.nth(0)).toContainText("Brass");
  await expect(cards.nth(0)).toContainText("BGG 8.6");
  await expect(cards.nth(1)).toContainText("Azul");
  await expect(cards.nth(2)).toContainText("Aardvark");
});

test("a count marked not good is no longer offered", async ({ page }) => {
  await addGame(page, "Codenames", async (form) => {
    await form.getByLabel("Fewest players").fill("2");
    await form.getByLabel("Most players").fill("8");
  });
  const ruledOut = page.getByRole("group", { name: "Not good with" }).getByRole("button", { name: "2", exact: true });
  await ruledOut.click();
  await expect(ruledOut).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("link", { name: "Back to collection" }).click();
  await page.locator(".filters select").first().selectOption("2");
  await expect(page.getByRole("link", { name: /Codenames/ })).toHaveCount(0);
  await page.locator(".filters select").first().selectOption("3");
  await expect(page.getByRole("link", { name: /Codenames/ })).toBeVisible();
});

test("a theme is kept across a reload", async ({ page }) => {
  await page.goto("/#/settings");
  await page.getByRole("button", { name: "Change theme" }).click();
  await page.getByRole("button", { name: "Gruvbox", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "gruvbox");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "gruvbox");
  await page.getByRole("button", { name: "Change theme" }).click();
  await expect(page.getByRole("button", { name: "Gruvbox", exact: true })).toHaveAttribute("aria-pressed", "true");
});

test("a backup made on one device restores on another", async ({ page, browser, baseURL }, testInfo) => {
  await addGame(page, "Wingspan");
  await page.goto("/#/settings");
  const [saved] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Download backup" }).click(),
  ]);
  expect(saved.suggestedFilename()).toMatch(/^tonightweplay-\d{4}-\d{2}-\d{2}\.json$/);
  const path = testInfo.outputPath("backup.json");
  await saved.saveAs(path);

  const context = await browser.newContext({ baseURL });
  const phone = await context.newPage();
  await phone.goto("/#/settings");
  await phone.getByLabel("Choose a backup file").setInputFiles(path);
  await phone.getByRole("button", { name: "Merge into this shelf" }).click();
  await expect(phone.getByRole("status")).toHaveText("Backup merged: 1 added, 0 updated, 0 removed.");
  await phone.goto("/#/");
  await expect(phone.getByRole("link", { name: /Wingspan/ })).toBeVisible();
  await phone.reload();
  await expect(phone.getByRole("link", { name: /Wingspan/ })).toBeVisible();
  await context.close();
});

test("a file that is not a backup changes nothing", async ({ page }) => {
  await addGame(page, "Root");
  await page.goto("/#/settings");
  await page.getByLabel("Choose a backup file").setInputFiles({
    name: "notes.json",
    mimeType: "application/json",
    buffer: Buffer.from('{"hello":"there"}'),
  });
  await page.getByRole("button", { name: "Replace this shelf" }).click();
  await page.getByRole("button", { name: "Replace", exact: true }).click();
  await expect(page.getByRole("status")).toHaveText("That file is not a Tonight We Play backup.");
  await page.goto("/#/");
  await expect(page.getByRole("link", { name: /Root/ })).toBeVisible();
});

test("a style we do not want tonight is dropped from the shelf", async ({ page }) => {
  await addGame(page, "Codenames", async (form) => {
    await form.getByLabel("Style").selectOption("party");
  });
  await addGame(page, "Agricola", async (form) => {
    await form.getByLabel("Style").selectOption("euro");
  });
  await page.goto("/");
  await expect(page.getByRole("group", { name: "Styles tonight" })).toBeHidden();
  await page.locator("summary", { hasText: "Styles tonight" }).click();
  const party = page.getByRole("group", { name: "Styles tonight" }).getByRole("button", { name: "Party (1)" });
  await expect(party).toHaveAttribute("aria-pressed", "true");
  await party.click();
  await expect(party).toHaveAttribute("aria-pressed", "false");
  await expect(page.getByRole("link", { name: /Codenames/ })).toHaveCount(0);
  await expect(page.getByRole("link", { name: /Agricola/ })).toBeVisible();
  await expect(page.getByText("1 of 2 games")).toBeVisible();
  await expect(page.getByText("Styles tonight · 1 dropped")).toBeVisible();
  await page.getByRole("button", { name: "Clear filters" }).click();
  await expect(page.getByRole("link", { name: /Codenames/ })).toBeVisible();
  await expect(party).toHaveAttribute("aria-pressed", "true");
});

test("a candidate for sale is marked and can be filtered", async ({ page }) => {
  await addGame(page, "Risk", async (form) => {
    await form.getByLabel("Candidate for sale").check();
  });
  await addGame(page, "Azul");
  await page.goto("/");
  await expect(page.getByRole("link", { name: /Risk/ })).toContainText("Candidate for sale");
  await page.getByText("More filters").click();
  await page.getByLabel("Candidates for sale").check();
  await expect(page.getByRole("link", { name: /Risk/ })).toBeVisible();
  await expect(page.getByRole("link", { name: /Azul/ })).toHaveCount(0);
});

test("a wished game is kept off the shelf until we buy it", async ({ page }) => {
  await addGame(page, "Azul");
  await page.goto("/#/wishlist");
  await expect(page.getByRole("heading", { name: "The wishlist is empty" })).toBeVisible();
  await page.getByRole("link", { name: "Add game" }).click();
  await page.getByLabel("Name", { exact: true }).fill("Jaipur");
  await page.getByRole("button", { name: "Save game" }).click();
  await expect(page.getByRole("heading", { name: "Jaipur", level: 1 })).toBeVisible();
  await page.getByRole("link", { name: "Back to wishlist" }).click();
  await expect(page.getByRole("link", { name: /Jaipur/ })).toBeVisible();
  await page.goto("/#/");
  await expect(page.getByText("1 of 1 games")).toBeVisible();
  await expect(page.getByRole("link", { name: /Jaipur/ })).toHaveCount(0);
  await page.goto("/#/wishlist");
  await page.getByRole("button", { name: "Bought Jaipur" }).click();
  await expect(page.getByRole("status")).toHaveText("Added to the shelf");
  await expect(page.getByRole("heading", { name: "The wishlist is empty" })).toBeVisible();
  await page.goto("/#/");
  await expect(page.getByText("2 of 2 games")).toBeVisible();
  await expect(page.getByRole("link", { name: /Jaipur/ })).toBeVisible();
});

test("coverage is an analysis on the collection", async ({ page }) => {
  await addGame(page, "Patchwork", async (form) => {
    await form.getByLabel("Fewest players").fill("2");
    await form.getByLabel("Most players").fill("4");
    await form.getByLabel("Longest time (minutes)").fill("20");
    await form.getByRole("group", { name: "Best with" }).getByRole("button", { name: "2", exact: true }).click();
  });
  await page.goto("/");
  await expect(page.getByRole("navigation").getByRole("link")).toHaveText(["Collection", "Wishlist", "Settings"]);
  await expect(page.locator(".gaps")).toHaveCount(0);
  await page.locator("summary", { hasText: "Coverage" }).click();
  await expect(page.locator(".gaps").getByRole("link", { name: "Patchwork" })).toBeVisible();
  await expect(page.locator(".gaps").getByRole("img", { name: "Empty place" })).toHaveCount(35);
  await page.getByRole("button", { name: "Shuffle" }).click();
  await expect(page.locator(".gaps").getByRole("link", { name: "Patchwork" })).toBeVisible();
});

const WINGSPAN = "https://boardgamegeek.com/boardgame/266192/wingspan";

test("a link shared to the app is added to the wishlist once, with its link", async ({ page }) => {
  const manifest = (await (await page.request.get("/manifest.webmanifest")).json()) as {
    share_target: { action: string; method: string; params: Record<string, string> };
  };
  expect(manifest.share_target).toEqual({ action: "./", method: "GET", params: { title: "title", text: "text", url: "url" } });
  const shared = new URLSearchParams({ text: WINGSPAN });
  await page.goto(`/?${shared}`);
  await expect(page.getByRole("status")).toHaveText("Wingspan added to the wishlist");
  await expect(page).toHaveURL(/\/#\/wishlist$/);
  await expect(page.getByText("1 wanted")).toBeVisible();
  await page.reload();
  await expect(page.getByText("1 wanted")).toBeVisible();
  await page.goto(`/?${new URLSearchParams({ title: "Wingspan | Board Game | BoardGameGeek", text: `${WINGSPAN}/credits` })}`);
  await expect(page.getByRole("status")).toHaveText("Wingspan is already listed");
  await expect(page.getByText("1 wanted")).toBeVisible();
  await page.getByRole("link", { name: /Wingspan/ }).click();
  await expect(page.getByRole("link", { name: "Open on BoardGameGeek" })).toHaveAttribute("href", WINGSPAN);
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Your shelf is empty" })).toBeVisible();
});

test("a shared page title names the game as the page does", async ({ page }) => {
  const shared = new URLSearchParams({
    title: "Istanbul: Mocha & Baksheesh | Board Game | BoardGameGeek",
    text: "https://boardgamegeek.com/boardgameexpansion/172505/istanbul-mocha-baksheesh",
  });
  await page.goto(`/?${shared}`);
  await expect(page.getByRole("link", { name: /Istanbul: Mocha & Baksheesh/ })).toBeVisible();
});

test("a copied link is added to the wishlist with one tap", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/#/wishlist");
  await page.getByRole("button", { name: "Add link" }).click();
  await expect(page.getByRole("alert")).toHaveText("Paste the link here.");
  await expect(page.getByLabel("Add from a link")).toBeFocused();
  await page.evaluate((link) => navigator.clipboard.writeText(link), WINGSPAN);
  await page.getByRole("button", { name: "Add link" }).click();
  await expect(page.getByRole("status")).toHaveText("Wingspan added to the wishlist");
  await expect(page.getByText("1 wanted")).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await page.evaluate((link) => navigator.clipboard.writeText(link), "https://boardgamegeek.com/boardgame/420087/a-wild-venture");
  await page.getByLabel("Add from a link").focus();
  await page.keyboard.press("ControlOrMeta+V");
  await expect(page.getByRole("link", { name: /A Wild Venture/ })).toBeVisible();
  await expect(page.getByLabel("Add from a link")).toHaveValue("");
  await expect(page.getByText("2 wanted")).toBeVisible();
});

test("a pasted link shows in the box, then lands on top of the wishlist", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/#/wishlist");
  const box = page.getByLabel("Add from a link");
  const wishes = page.locator(".games .game-name");
  for (const link of [WINGSPAN, "https://boardgamegeek.com/boardgame/420087/a-wild-venture"]) {
    await box.fill(link);
    await page.getByRole("button", { name: "Add link" }).click();
  }
  await expect(wishes).toHaveText(["A Wild Venture", "Wingspan"]);
  await page.evaluate((link) => navigator.clipboard.writeText(link), "https://boardgamegeek.com/boardgame/13/catan");
  await box.focus();
  await page.evaluate(() => {
    const input = document.querySelector<HTMLInputElement>(".quick input");
    input?.addEventListener("paste", () => queueMicrotask(() => input.setAttribute("data-landed", input.value)));
  });
  await page.keyboard.press("ControlOrMeta+V");
  await expect(wishes).toHaveText(["Catan", "A Wild Venture", "Wingspan"]);
  await expect(box).toHaveAttribute("data-landed", "https://boardgamegeek.com/boardgame/13/catan");
  await expect(box).toHaveValue("");
  await expect(box).not.toBeFocused();
  await expect(page.locator(".wish.fresh .game-name")).toHaveText("Catan");
  await box.fill(`${WINGSPAN}/credits`);
  await page.getByRole("button", { name: "Add link" }).click();
  await expect(page.getByRole("status")).toHaveText("Wingspan is already listed");
  await expect(page.locator(".wish.fresh .game-name")).toHaveText("Wingspan");
  await expect(wishes).toHaveText(["Catan", "A Wild Venture", "Wingspan"]);
});

test("a link that is not to a game is refused in words", async ({ page }) => {
  await page.goto("/#/wishlist");
  await page.getByLabel("Add from a link").fill("https://example.org/some/page");
  await page.getByRole("button", { name: "Add link" }).click();
  await expect(page.getByRole("alert")).toHaveText("Paste a BoardGameGeek link.");
  await expect(page.getByRole("heading", { name: "The wishlist is empty" })).toBeVisible();
  await page.goto("/#/new");
  await page.getByLabel("Name", { exact: true }).fill("Azul");
  await page.getByLabel("BoardGameGeek link").fill("https://example.org/azul");
  await page.getByRole("button", { name: "Save game" }).click();
  await expect(page.getByRole("alert")).toHaveText("Paste a BoardGameGeek link.");
  await page.getByLabel("BoardGameGeek link").fill("https://www.boardgamegeek.com/boardgame/230802/azul/ratings");
  await page.getByRole("button", { name: "Save game" }).click();
  await expect(page.getByRole("link", { name: "Open on BoardGameGeek" })).toHaveAttribute(
    "href",
    "https://boardgamegeek.com/boardgame/230802/azul",
  );
});
