<script lang="ts">
  import type { SpreadRow } from "../engine/wire.generated";
  import { plural, t } from "../kit/i18n.svelte";
  import { EVERYTHING } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";

  const roll = (): number => crypto.getRandomValues(new Uint32Array(1))[0] ?? 0;
  let seed = $state(roll());

  const view = $derived(session.read({ op: "shelf", filter: { ...EVERYTHING, seed } }));
  const places = $derived(Array.from({ length: view?.spread.places ?? 0 }, (_, at) => at));

  function players(row: SpreadRow): string {
    return row.more ? t("spread.more", { n: row.players }) : plural("spread.players", row.players);
  }
</script>

<header class="bar">
  <h1>{t("spread.title")}</h1>
  {#if view && view.total > 0}<button class="button" onclick={() => (seed = roll())}>{t("spread.shuffle")}</button>{/if}
</header>

{#if view && view.total === 0}
  <section class="notice">
    <p class="faded">{t("spread.empty")}</p>
  </section>
{:else if view}
  <p class="faded">{t("spread.explain", { places: view.spread.places, minutes: view.spread.shortMinutes })}</p>
  {#each view.spread.rows as row (row.players)}
    <section class="card gaps">
      <h2>{players(row)}</h2>
      {#each row.cells as cell, at (at)}
        <div class="gap-class">
          <h3>{session.vocab.classes[at]?.label}</h3>
          <div class="places">
            {#each places as place (place)}
              {@render spot(cell.games[place])}
            {/each}
          </div>
        </div>
      {/each}
    </section>
  {/each}
  {#if view.spread.unplaced}<p class="faded">{plural("spread.unplaced", view.spread.unplaced)}</p>{/if}
  {#if view.spread.untimed}<p class="faded">{plural("spread.untimed", view.spread.untimed)}</p>{/if}
{/if}

{#snippet spot(game: { id: string; name: string } | undefined)}
  {#if game}
    <a class="place filled" href={`#/game/${encodeURIComponent(game.id)}`} aria-label={game.name} title={game.name}>
      {#if session.images[game.id]}
        <img src={session.images[game.id]} alt="" loading="lazy" />
      {:else}
        <span>{game.name}</span>
      {/if}
    </a>
  {:else}
    <span class="place" role="img" aria-label={t("spread.gap")}></span>
  {/if}
{/snippet}
