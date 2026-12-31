<script lang="ts">
  import { plural, t } from "../kit/i18n.svelte";
  import { label, minutesText, newId, playersText, ratingText, stampText } from "../lib/format";
  import { go } from "../lib/route.svelte";
  import { session } from "../state/session.svelte";

  let { id }: { id: string } = $props();

  const detail = $derived(session.read({ op: "game", id }));
  const fields = $derived(detail?.game.fields);

  const MOST_COUNTS = 12;
  const counts = $derived.by(() => {
    if (!fields) return [];
    const low = fields.minPlayers || fields.maxPlayers;
    const high = Math.min(fields.maxPlayers || fields.minPlayers, MOST_COUNTS);
    return low && high >= low ? Array.from({ length: high - low + 1 }, (_, i) => low + i) : [];
  });

  let confirming = $state(false);

  const home = $derived(detail?.game.wished ? { href: "#/wishlist", label: "game.back.wishlist" } : { href: "#/", label: "game.back" });

  function buy(): void {
    session.write({ op: "buyGame", id, now: Date.now() });
    session.say(t("wishlist.bought"));
  }

  function toggleBad(n: number): void {
    if (!fields) return;
    const badPlayers = fields.badPlayers.includes(n) ? fields.badPlayers.filter((kept) => kept !== n) : [...fields.badPlayers, n];
    session.write({ op: "saveGame", id, fields: { ...fields, badPlayers }, now: Date.now() });
  }

  function logPlay(): void {
    session.write({ op: "logPlay", id: newId(), gameId: id, now: Date.now() });
    session.say(t("play.saved"));
  }

  function deletePlay(playId: string): void {
    session.write({ op: "deletePlay", id: playId, now: Date.now() });
    session.say(t("play.deleted"));
  }

  function deleteGame(): void {
    const back = home.href;
    session.write({ op: "deleteGame", id, now: Date.now() });
    session.say(t("game.deleted"));
    go(back.slice(1));
  }
</script>

<a class="back" href={home.href}>‹ {t(home.label)}</a>

{#if !detail || !fields}
  <p class="faded">{t("game.missing")}</p>
{:else}
  <header class="bar">
    <h1>{fields.name}</h1>
    {#if !session.viewing}<a class="button" href={`#/edit/${encodeURIComponent(id)}`}>{t("game.edit")}</a>{/if}
  </header>
  {#if detail.game.wished && !session.viewing}
    <div class="actions">
      <button class="button primary" onclick={buy}>{t("wishlist.buy")}</button>
    </div>
  {/if}

  <section class="card facts">
    {#if session.images[id]}<img class="box" src={session.images[id]} alt="" />{/if}
    <p>
      {[
        playersText(fields),
        minutesText(fields),
        fields.style && label(session.vocab.styles, fields.style),
        fields.cooperative && t("game.cooperative"),
        fields.weight && t("game.weight", { n: fields.weight }),
        ratingText(fields),
      ]
        .filter(Boolean)
        .join(" · ")}
    </p>
    {#if fields.bestPlayers.length}<p class="faded">{t("game.best", { counts: fields.bestPlayers.join(", ") })}</p>{/if}
    {#if counts.length && !session.viewing}
      <fieldset class="chips">
        <legend>{t("form.bad")}</legend>
        {#each counts as n (n)}
          <button type="button" class="chip" aria-pressed={fields.badPlayers.includes(n)} onclick={() => toggleBad(n)}>{n}</button>
        {/each}
      </fieldset>
    {/if}
    <div class="marks">
      {#if fields.status !== "owned"}<span class="mark">{label(session.vocab.statuses, fields.status)}</span>{/if}
      {#if fields.forSale}<span class="mark">{t("game.forSale")}</span>{/if}
      {#if fields.liking}<span class="mark strong">{t("game.ourRating", { rating: label(session.vocab.likings, fields.liking) })}</span>{/if}
      {#each fields.occasions as token (token)}<span class="mark">{label(session.vocab.occasions, token)}</span>{/each}
    </div>
    {#if fields.subcategories.length}
      <p><span class="faded">{t("form.subcategories")}:</span> {fields.subcategories.join(", ")}</p>
    {/if}
    {#if detail.link}
      <p>
        <a href={detail.link} target="_blank" rel="noopener noreferrer">{t("game.link", { site: t(`site.${detail.site}`) })}</a>
      </p>
    {/if}
  </section>

  <header class="bar">
    <h2>{t("play.title")} · {plural("count.plays", detail.game.plays)}</h2>
    {#if !session.viewing}<button class="button primary" onclick={logPlay}>{t("play.log")}</button>{/if}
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
          {#if !session.viewing}
            <button class="remove" aria-label={t("play.delete", { day: stampText(entry.at) })} onclick={() => deletePlay(entry.id)}>
              ×
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  <section class="end">
    {#if session.viewing}
      <span></span>
    {:else if confirming}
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
