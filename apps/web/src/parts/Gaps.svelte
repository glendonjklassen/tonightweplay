<script lang="ts">
  import type { SpreadRow } from "../engine/wire.generated";
  import { plural, t } from "../kit/i18n.svelte";
  import { EVERYTHING } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";

  const roll = (): number => crypto.getRandomValues(new Uint32Array(1))[0] ?? 0;
  let seed = $state(roll());

  const spread = $derived(session.read({ op: "shelf", filter: { ...EVERYTHING, seed } })?.spread);
  const places = $derived(Array.from({ length: spread?.places ?? 0 }, (_, at) => at));

  function players(row: SpreadRow): string {
    return row.more ? t("spread.more", { n: row.players }) : plural("spread.players", row.players);
  }
</script>

{#if spread}
  <div class="gaps" style:--classes={session.vocab.classes.length}>
    <span class="gap-head">{t("filter.players")}</span>
    {#each session.vocab.classes as term (term.token)}<span class="gap-head">{term.label}</span>{/each}
    {#each spread.rows as row (row.players)}
      <span class="gap-count" aria-label={players(row)}>{row.more ? t("spread.more.short", { n: row.players }) : row.players}</span>
      {#each row.cells as cell, at (at)}
        <div class="places">
          {#each places as place (place)}
            {@render spot(cell.games[place])}
          {/each}
        </div>
      {/each}
    {/each}
  </div>
  <div class="actions">
    <button class="button" onclick={() => (seed = roll())}>{t("spread.shuffle")}</button>
  </div>
  <p class="faded small">{t("spread.explain", { places: spread.places, minutes: spread.shortMinutes })}</p>
  {#if spread.unplaced}<p class="faded small">{plural("spread.unplaced", spread.unplaced)}</p>{/if}
  {#if spread.untimed}<p class="faded small">{plural("spread.untimed", spread.untimed)}</p>{/if}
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
