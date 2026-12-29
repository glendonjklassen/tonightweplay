<script lang="ts">
  import type { WireGame } from "../engine/wire.generated";
  import { plural, t } from "../kit/i18n.svelte";
  import { label, minutesText, playersText, ratingText } from "../lib/format";
  import { session } from "../state/session.svelte";

  let { game, reasons = [] }: { game: WireGame; reasons?: string[] } = $props();

  const fields = $derived(game.fields);
  const image = $derived(session.images[game.id]);
  const facts = $derived(
    [playersText(fields), minutesText(fields), fields.style && label(session.vocab.styles, fields.style), ratingText(fields)].filter(Boolean),
  );
  const marks = $derived(
    [
      !game.wished && fields.status !== "owned" && label(session.vocab.statuses, fields.status),
      fields.forSale && t("game.forSale"),
      ...(reasons.length
        ? reasons.map((token) => label(session.vocab.reasons, token))
        : [fields.liking && t("game.ourRating", { rating: label(session.vocab.likings, fields.liking) }), ...fields.occasions.map((token) => label(session.vocab.occasions, token))]),
    ].filter((mark): mark is string => !!mark),
  );
</script>

<a class={["card", "game", image && "pictured"]} href={`#/game/${encodeURIComponent(game.id)}`}>
  {#if image}<img class="game-image" src={image} alt="" loading="lazy" />{/if}
  <span class="game-name">{fields.name}</span>
  <span class="game-plays">{plural("count.plays", game.plays)}</span>
  {#if facts.length}<span class="game-facts">{facts.join(" · ")}</span>{/if}
  {#if marks.length}
    <span class="marks">
      {#each marks as mark (mark)}<span class="mark">{mark}</span>{/each}
    </span>
  {/if}
</a>
