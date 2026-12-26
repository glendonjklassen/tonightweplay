<script lang="ts">
  import type { WireGame } from "../engine/wire.generated";
  import { plural, t } from "../kit/i18n.svelte";
  import { label, minutesText, playersText } from "../lib/format";
  import { session } from "../state/session.svelte";

  let { game, reasons = [] }: { game: WireGame; reasons?: string[] } = $props();

  const fields = $derived(game.fields);
  const facts = $derived(
    [playersText(fields), minutesText(fields), fields.style && label(session.vocab.styles, fields.style)].filter(Boolean),
  );
  const marks = $derived(
    reasons.length
      ? reasons.map((token) => label(session.vocab.reasons, token))
      : [
          fields.status !== "owned" && label(session.vocab.statuses, fields.status),
          fields.forSale && t("game.forSale"),
          fields.liking && label(session.vocab.likings, fields.liking),
          ...fields.occasions.map((token) => label(session.vocab.occasions, token)),
        ].filter((mark): mark is string => !!mark),
  );
</script>

<a class="card game" href={`#/game/${encodeURIComponent(game.id)}`}>
  <span class="game-name">{fields.name}</span>
  <span class="game-plays">{plural("count.plays", game.plays)}</span>
  {#if facts.length}<span class="game-facts">{facts.join(" · ")}</span>{/if}
  {#if marks.length}
    <span class="marks">
      {#each marks as mark (mark)}<span class="mark">{mark}</span>{/each}
    </span>
  {/if}
</a>
