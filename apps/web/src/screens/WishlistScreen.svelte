<script lang="ts">
  import { t } from "../kit/i18n.svelte";
  import GameCard from "../parts/GameCard.svelte";
  import { WISHES } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";

  const view = $derived(session.read({ op: "shelf", filter: WISHES }));

  function buy(id: string): void {
    session.write({ op: "buyGame", id, now: Date.now() });
    session.say(t("wishlist.bought"));
  }
</script>

<header class="bar">
  <h1>{t("wishlist.title")}</h1>
  {#if !session.viewing}<a class="button primary" href="#/new/wishlist">{t("wishlist.add")}</a>{/if}
</header>

{#if view && view.listed === 0}
  <section class="notice">
    <h2>{t("wishlist.empty.title")}</h2>
    <p class="faded">{t("wishlist.empty.body")}</p>
  </section>
{:else if view}
  <p class="count faded">{t("wishlist.count", { n: view.listed })}</p>
  <ul class="games">
    {#each view.rows as row (row.game.id)}
      <li class="wish">
        <GameCard game={row.game} />
        {#if !session.viewing}
          <button class="button" aria-label={t("wishlist.buy.named", { name: row.game.fields.name })} onclick={() => buy(row.game.id)}>
            {t("wishlist.buy")}
          </button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}
