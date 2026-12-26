<script lang="ts">
  import type { SpreadRow, WireTerm } from "../engine/wire.generated";
  import { plural, t } from "../kit/i18n.svelte";
  import { session } from "../state/session.svelte";

  const view = $derived(session.read({ op: "shelf", filter: { query: "", status: "", style: "", liking: "", occasion: "", players: 0, forSale: false, sort: "" } }));

  function label(terms: WireTerm[], token: string): string {
    return terms.find((term) => term.token === token)?.label ?? token;
  }

  function players(row: SpreadRow): string {
    return row.more ? t("spread.more", { n: row.players }) : plural("spread.players", row.players);
  }
</script>

<header class="bar">
  <h1>{t("spread.title")}</h1>
</header>

{#if view && view.total === 0}
  <section class="notice">
    <p class="faded">{t("spread.empty")}</p>
  </section>
{:else if view}
  <p class="faded">{t("spread.explain", { minutes: view.spread.shortMinutes })}</p>
  <section class="card medals" style:--classes={session.vocab.classes.length}>
    <span></span>
    {#each session.vocab.classes as term (term.token)}<h2>{term.label}</h2>{/each}
    {#each view.spread.rows as row (row.players)}
      <h3>{players(row)}</h3>
      {#each row.cells as cell, at (at)}
        <div class="medal" data-medal={cell.medal} aria-label={t("spread.cell", { label: label(session.vocab.medals, cell.medal), n: cell.count })}>
          <span class="disc" aria-hidden="true">{cell.count}</span>
          <span class="tier" aria-hidden="true">{label(session.vocab.medals, cell.medal)}</span>
        </div>
      {/each}
    {/each}
  </section>
  {#if view.spread.unplaced}<p class="faded">{plural("spread.unplaced", view.spread.unplaced)}</p>{/if}
  {#if view.spread.untimed}<p class="faded">{plural("spread.untimed", view.spread.untimed)}</p>{/if}
{/if}
