<script lang="ts">
  import { plural, t } from "../kit/i18n.svelte";
  import Chips from "../parts/Chips.svelte";
  import GameCard from "../parts/GameCard.svelte";
  import { tonightAsk } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";

  const TIMES = [0, 30, 45, 60, 90, 120, 180];
  const MOST_PLAYERS = 12;

  const found = $derived(session.read({ op: "tonight", ask: { ...tonightAsk, now: Date.now() } }));

  function step(by: number): void {
    tonightAsk.players = Math.min(Math.max(tonightAsk.players + by, 1), MOST_PLAYERS);
  }
</script>

<header class="bar">
  <h1>{t("tonight.title")}</h1>
</header>

<section class="card form">
  <div class="stepper" role="group" aria-label={t("tonight.players")}>
    <span class="stepper-label">{t("tonight.players")}</span>
    <button class="button round" aria-label={t("tonight.fewer")} onclick={() => step(-1)}>−</button>
    <output aria-live="polite">{tonightAsk.players}</output>
    <button class="button round" aria-label={t("tonight.more")} onclick={() => step(1)}>+</button>
  </div>

  <fieldset class="chips">
    <legend>{t("tonight.time")}</legend>
    {#each TIMES as minutes (minutes)}
      <button
        type="button"
        class="chip"
        aria-pressed={tonightAsk.minutes === minutes}
        onclick={() => (tonightAsk.minutes = minutes)}
      >
        {minutes ? t("tonight.time.minutes", { n: minutes }) : t("filter.any")}
      </button>
    {/each}
  </fieldset>

  <Chips label={t("tonight.occasion")} terms={session.vocab.occasions} bind:value={tonightAsk.occasion} unset={t("filter.any")} />
</section>

{#if found && found.owned === 0}
  <section class="notice">
    <p class="faded">{t("tonight.empty")}</p>
    <a class="button primary" href="#/new">{t("shelf.add")}</a>
  </section>
{:else if found && found.picks.length === 0}
  <p class="faded">{t("tonight.none")}</p>
{:else if found}
  <p class="count faded">{plural("tonight.count", found.picks.length)}</p>
  <ol class="games">
    {#each found.picks as pick (pick.game.id)}
      <li><GameCard game={pick.game} reasons={pick.reasons} /></li>
    {/each}
  </ol>
{/if}
