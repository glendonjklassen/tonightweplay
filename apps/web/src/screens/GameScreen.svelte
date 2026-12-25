<script lang="ts">
  import { plural, t } from "../kit/i18n.svelte";
  import { label, minutesText, newId, playersText, stampText } from "../lib/format";
  import { go } from "../lib/route.svelte";
  import { session } from "../state/session.svelte";

  let { id }: { id: string } = $props();

  const detail = $derived(session.read({ op: "game", id }));
  const fields = $derived(detail?.game.fields);

  let confirming = $state(false);

  function logPlay(): void {
    session.write({ op: "logPlay", id: newId(), gameId: id, now: Date.now() });
    session.say(t("play.saved"));
  }

  function deletePlay(playId: string): void {
    session.write({ op: "deletePlay", id: playId, now: Date.now() });
    session.say(t("play.deleted"));
  }

  function deleteGame(): void {
    session.write({ op: "deleteGame", id, now: Date.now() });
    session.say(t("game.deleted"));
    go("/");
  }

</script>

<a class="back" href="#/">‹ {t("game.back")}</a>

{#if !detail || !fields}
  <p class="faded">{t("game.missing")}</p>
{:else}
  <header class="bar">
    <h1>{fields.name}</h1>
    <a class="button" href={`#/edit/${encodeURIComponent(id)}`}>{t("game.edit")}</a>
  </header>

  <section class="card facts">
    <p>
      {[
        playersText(fields),
        minutesText(fields),
        fields.style && label(session.vocab.styles, fields.style),
        fields.cooperative && t("game.cooperative"),
        fields.weight && t("game.weight", { n: fields.weight }),
      ]
        .filter(Boolean)
        .join(" · ")}
    </p>
    {#if fields.bestPlayers.length}<p class="faded">{t("game.best", { counts: fields.bestPlayers.join(", ") })}</p>{/if}
    <div class="marks">
      {#if fields.status !== "owned"}<span class="mark">{label(session.vocab.statuses, fields.status)}</span>{/if}
      {#if fields.liking}<span class="mark strong">{label(session.vocab.likings, fields.liking)}</span>{/if}
      {#each fields.occasions as token (token)}<span class="mark">{label(session.vocab.occasions, token)}</span>{/each}
    </div>
    {#if fields.subcategories.length}
      <p><span class="faded">{t("form.subcategories")}:</span> {fields.subcategories.join(", ")}</p>
    {/if}
    {#if fields.themes.length}
      <p><span class="faded">{t("form.themes")}:</span> {fields.themes.join(", ")}</p>
    {/if}
    {#if fields.notes}<p class="notes">{fields.notes}</p>{/if}
  </section>

  <header class="bar">
    <h2>{t("play.title")} · {plural("count.plays", detail.game.plays)}</h2>
    <button class="button primary" onclick={logPlay}>{t("play.log")}</button>
  </header>
  <p class="faded">
    {detail.game.lastPlayed ? t("game.lastPlayed", { day: stampText(detail.game.lastPlayed) }) : t("game.neverPlayed")}
    {#if fields.playsBefore}· {plural("play.before", fields.playsBefore)}{/if}
  </p>

  {#if detail.plays.length === 0}
    <p class="faded">{t("play.none")}</p>
  {:else}
    <ul class="plays">
      {#each detail.plays as entry (entry.id)}
        <li class="card play">
          <span>{stampText(entry.at)}</span>
          <button class="remove" aria-label={t("play.delete", { day: stampText(entry.at) })} onclick={() => deletePlay(entry.id)}>
            ×
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <section class="end">
    {#if confirming}
      <p>{t("game.delete.confirm")}</p>
      <div class="actions">
        <button class="button danger" onclick={deleteGame}>{t("game.delete.yes")}</button>
        <button class="button" onclick={() => (confirming = false)}>{t("common.cancel")}</button>
      </div>
    {:else}
      <button class="link danger" onclick={() => (confirming = true)}>{t("game.delete")}</button>
    {/if}
  </section>
{/if}
