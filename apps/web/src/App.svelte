<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "./kit/i18n.svelte";
  import { router } from "./lib/route.svelte";
  import { download } from "./lib/backupFile";
  import { today } from "./lib/format";
  import { session } from "./state/session.svelte";
  import { share } from "./state/share.svelte";
  import { wish } from "./state/wish.svelte";
  import GameForm from "./screens/GameForm.svelte";
  import GameScreen from "./screens/GameScreen.svelte";
  import JoinScreen from "./screens/JoinScreen.svelte";
  import SettingsScreen from "./screens/SettingsScreen.svelte";
  import ShelfScreen from "./screens/ShelfScreen.svelte";
  import WishlistScreen from "./screens/WishlistScreen.svelte";

  void session.boot();

  const at = $derived(router.at);
  const TABS = [
    { screen: "shelf", href: "#/", label: "nav.shelf" },
    { screen: "wishlist", href: "#/wishlist", label: "nav.wishlist" },
    { screen: "settings", href: "#/settings", label: "nav.settings" },
  ] as const;

  $effect(() => {
    if (session.phase === "ready" && session.rev >= 0) share.soon();
  });

  $effect(() => share.watch());

  $effect(() => {
    if (session.phase !== "ready") return;
    untrack(() => {
      const shared = router.takeShared();
      const problem = shared ? wish(shared) : "";
      if (problem) session.say(problem);
    });
  });

  async function stopViewing(): Promise<void> {
    await share.stopViewing();
    session.say(t("view.stopped"));
  }

  function saveUnreadable(): void {
    download(new File([session.unreadable], `tonightweplay-unreadable-${today()}.txt`, { type: "text/plain" }));
  }
</script>

<svelte:document onvisibilitychange={() => document.visibilityState === "visible" && share.soon()} />

{#if session.phase === "booting"}
  <div class="boot" aria-busy="true"></div>
{:else if session.phase === "failed"}
  <main class="page">
    <section class="notice">
      <h1>{t("boot.failed")}</h1>
      <p class="faded">{session.problem}</p>
    </section>
  </main>
{:else if session.phase === "unreadable"}
  <main class="page">
    <section class="notice">
      <h1>{t("boot.unreadable.title")}</h1>
      <div class="actions">
        <button class="button primary" onclick={saveUnreadable}>{t("boot.unreadable.download")}</button>
        <button class="button" onclick={() => session.startEmpty()}>{t("boot.unreadable.fresh")}</button>
      </div>
    </section>
  </main>
{:else}
  <main class="page">
    {#if session.viewing}
      <aside class="card viewing">
        <span>{t("view.banner")}</span>
        <button class="button" onclick={stopViewing}>{t("view.stop")}</button>
      </aside>
    {/if}
    {#if at.screen === "settings"}
      <SettingsScreen />
    {:else if at.screen === "wishlist"}
      <WishlistScreen />
    {:else if at.screen === "new" && !session.viewing}
      {#key at.status}<GameForm status={at.status} />{/key}
    {:else if at.screen === "edit" && !session.viewing}
      {#key at.id}<GameForm id={at.id} />{/key}
    {:else if at.screen === "join"}
      {#key at.id}<JoinScreen code={at.id} />{/key}
    {:else if at.screen === "view"}
      {#key at.id}<JoinScreen code={at.id} reading />{/key}
    {:else if at.screen === "game"}
      {#key at.id}<GameScreen id={at.id} />{/key}
    {:else}
      <ShelfScreen />
    {/if}
  </main>
  <nav class="tabs">
    {#each TABS as tab (tab.screen)}
      <a href={tab.href} aria-current={at.screen === tab.screen ? "page" : undefined}>{t(tab.label)}</a>
    {/each}
  </nav>
{/if}

{#if session.toast}
  <div class="toast" role="status">{session.toast}</div>
{/if}
