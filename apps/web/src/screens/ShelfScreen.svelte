<script lang="ts">
  import { t } from "../kit/i18n.svelte";
  import { label } from "../lib/format";
  import Chips from "../parts/Chips.svelte";
  import GameCard from "../parts/GameCard.svelte";
  import Coverage from "../parts/Coverage.svelte";
  import TermSelect from "../parts/TermSelect.svelte";
  import { clearFilter, filtering, shelfFilter } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";

  const PLAYER_COUNTS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
  const TIMES = [15, 30, 45, 60, 90, 120, 180];
  let coverageOpen = $state(false);
  const view = $derived(session.read({ op: "shelf", filter: { ...shelfFilter, now: Date.now() } }));
  const styles = $derived(
    (view?.styles ?? []).map((style) => ({
      token: style.token,
      label: t("filter.styleCount", { name: style.token ? label(session.vocab.styles, style.token) : t("filter.noStyle"), n: style.count }),
    })),
  );
  const dropped = $derived(styles.filter((term) => shelfFilter.withoutStyles.includes(term.token)).length);
</script>

<header class="bar">
  <h1>{t("shelf.title")}</h1>
  {#if !session.viewing}<a class="button primary" href="#/new">{t("shelf.add")}</a>{/if}
</header>

{#if view && view.listed === 0 && !filtering()}
  <section class="notice">
    <h2>{t("shelf.empty.title")}</h2>
    {#if !session.viewing}
      <p class="faded">{t("shelf.empty.body")}</p>
      <a class="button primary" href="#/new">{t("shelf.empty.add")}</a>
    {/if}
  </section>
{:else if view}
  <input
    class="search"
    type="search"
    placeholder={t("shelf.search")}
    aria-label={t("shelf.search")}
    bind:value={shelfFilter.query}
  />
  <div class="filters">
    <label class="field">
      <span>{t("filter.players")}</span>
      <select bind:value={shelfFilter.players}>
        <option value={0}>{t("filter.any")}</option>
        {#each PLAYER_COUNTS as n (n)}<option value={n}>{n}</option>{/each}
      </select>
    </label>
    <label class="field">
      <span>{t("filter.time")}</span>
      <select bind:value={shelfFilter.minutes}>
        <option value={0}>{t("filter.any")}</option>
        {#each TIMES as n (n)}<option value={n}>{t("filter.minutes", { n })}</option>{/each}
      </select>
    </label>
    <TermSelect label={t("filter.occasion")} terms={session.vocab.occasions} bind:value={shelfFilter.occasion} unset={t("filter.any")} />
    <TermSelect label={t("filter.sort")} terms={session.vocab.sorts} bind:value={shelfFilter.sort} />
  </div>
  {#if styles.length}
    <details class="more">
      <summary>{dropped ? t("filter.styles.dropped", { n: dropped }) : t("filter.styles")}</summary>
      <Chips
      label={t("filter.styles")}
      terms={styles}
      bind:values={() => styles.map((term) => term.token).filter((token) => !shelfFilter.withoutStyles.includes(token)),
      (kept) => (shelfFilter.withoutStyles = styles.map((term) => term.token).filter((token) => !kept.includes(token)))}
      many
      />
    </details>
  {/if}
  <details class="more">
    <summary>{t("filter.more")}</summary>
    <div class="filters">
      <TermSelect label={t("filter.style")} terms={session.vocab.styles} bind:value={shelfFilter.style} unset={t("filter.any")} />
      <TermSelect label={t("filter.liking")} terms={session.vocab.likings} bind:value={shelfFilter.liking} unset={t("filter.any")} />
      <TermSelect label={t("filter.status")} terms={session.vocab.statuses} bind:value={shelfFilter.status} unset={t("filter.any")} />
      <label class="check">
        <input type="checkbox" bind:checked={shelfFilter.forSale} />
        <span>{t("filter.forSale")}</span>
      </label>
    </div>
  </details>
  <details class="more" bind:open={coverageOpen}>
    <summary>{t("spread.title")}</summary>
    {#if coverageOpen}<Coverage />{/if}
  </details>
  <p class="count faded">
    {t("shelf.count", { shown: view.rows.length, total: view.listed })}
    {#if filtering()}<button class="link" onclick={clearFilter}>{t("shelf.clear")}</button>{/if}
  </p>
  {#if view.rows.length === 0}
    <p class="faded">{t("shelf.none")}</p>
  {/if}
  <ul class="games">
    {#each view.rows as row (row.game.id)}
      <li><GameCard game={row.game} reasons={row.reasons} /></li>
    {/each}
  </ul>
{/if}
