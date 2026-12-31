<script lang="ts">
  import type { GameFields } from "../engine/wire.generated";
  import { t } from "../kit/i18n.svelte";
  import { newId } from "../lib/format";
  import { go, router } from "../lib/route.svelte";
  import Chips from "../parts/Chips.svelte";
  import NumberField from "../parts/NumberField.svelte";
  import TagInput from "../parts/TagInput.svelte";
  import TermSelect from "../parts/TermSelect.svelte";
  import { EVERYTHING } from "../state/filter.svelte";
  import { session, wordFault } from "../state/session.svelte";

  let { id = "", status = "" }: { id?: string; status?: string } = $props();

  const WEIGHTS = [1, 2, 3, 4, 5];
  const MOST_COUNTS = 12;

  function start(): GameFields {
    const existing = id ? session.read({ op: "game", id }) : null;
    if (existing) return structuredClone(existing.game.fields);
    const shared = router.takeShared();
    return {
      name: shared ? (session.read({ op: "nameShared", ...shared })?.name ?? "") : "",
      status: status || "owned",
      minPlayers: 0,
      maxPlayers: 0,
      bestPlayers: [],
      badPlayers: [],
      minMinutes: 0,
      maxMinutes: 0,
      weight: 0,
      style: "",
      cooperative: false,
      subcategories: [],
      liking: "",
      occasions: [],
      playsBefore: 0,
      forSale: false,
      bggRating: 0,
    };
  }

  let fields = $state<GameFields>(start());
  let problem = $state("");

  const cancel = $derived(id ? `#/game/${encodeURIComponent(id)}` : status ? `#/${encodeURIComponent(status)}` : "#/");

  const facets = $derived(session.read({ op: "shelf", filter: EVERYTHING }));
  const counts = $derived.by(() => {
    const low = fields.minPlayers || fields.maxPlayers;
    const high = Math.min(fields.maxPlayers || fields.minPlayers, MOST_COUNTS);
    return low && high >= low ? Array.from({ length: high - low + 1 }, (_, i) => low + i) : [];
  });

  function nameIt(): void {
    const named = session.read({ op: "nameShared", title: "", text: fields.name, url: "" });
    if (named?.name) fields.name = named.name;
  }

  function toggleBest(n: number): void {
    fields.bestPlayers = fields.bestPlayers.includes(n)
      ? fields.bestPlayers.filter((kept) => kept !== n)
      : [...fields.bestPlayers, n];
  }

  function toggleBad(n: number): void {
    fields.badPlayers = fields.badPlayers.includes(n) ? fields.badPlayers.filter((kept) => kept !== n) : [...fields.badPlayers, n];
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    try {
      const saved = session.write({ op: "saveGame", id: id || newId(), fields, now: Date.now() });
      session.say(t("form.saved"));
      go(`/game/${encodeURIComponent(saved.id)}`);
    } catch (error) {
      problem = wordFault(error);
    }
  }
</script>

<a class="back" href={cancel}>‹ {t("common.cancel")}</a>
<header class="bar">
  <h1>{id ? t("form.edit") : t("form.new")}</h1>
</header>

<form class="form" onsubmit={save}>
  <label class="field">
    <span>{t("form.name")}</span>
    <input bind:value={fields.name} onchange={nameIt} required autocomplete="off" />
  </label>

  <div class="pair">
    <NumberField label={t("form.players.min")} bind:value={fields.minPlayers} max={99} />
    <NumberField label={t("form.players.max")} bind:value={fields.maxPlayers} max={99} />
  </div>
  {#if counts.length > 1}
    <fieldset class="chips">
      <legend>{t("form.best")}</legend>
      {#each counts as n (n)}
        <button type="button" class="chip" aria-pressed={fields.bestPlayers.includes(n)} onclick={() => toggleBest(n)}>
          {n}
        </button>
      {/each}
    </fieldset>
    <fieldset class="chips">
      <legend>{t("form.bad")}</legend>
      {#each counts as n (n)}
        <button type="button" class="chip" aria-pressed={fields.badPlayers.includes(n)} onclick={() => toggleBad(n)}>
          {n}
        </button>
      {/each}
    </fieldset>
  {/if}

  <div class="pair">
    <NumberField label={t("form.minutes.min")} bind:value={fields.minMinutes} max={9999} />
    <NumberField label={t("form.minutes.max")} bind:value={fields.maxMinutes} max={9999} />
  </div>

  <div class="pair">
    <TermSelect label={t("form.style")} terms={session.vocab.styles} bind:value={fields.style} unset={t("form.unset")} />
    <label class="field">
      <span>{t("form.weight")}</span>
      <select bind:value={fields.weight}>
        <option value={0}>{t("form.unset")}</option>
        {#each WEIGHTS as n (n)}<option value={n}>{t(`form.weight.${n}`)}</option>{/each}
      </select>
    </label>
  </div>

  <label class="check">
    <input type="checkbox" bind:checked={fields.cooperative} />
    <span>{t("form.cooperative")}</span>
  </label>

  <TagInput
    label={t("form.subcategories")}
    hint={t("form.subcategories.hint")}
    bind:values={fields.subcategories}
    suggestions={facets?.subcategories ?? []}
  />

  <Chips label={t("form.liking")} terms={session.vocab.likings} bind:value={fields.liking} unset={t("form.liking.unset")} />
  <Chips label={t("form.occasions")} terms={session.vocab.occasions} bind:values={fields.occasions} many />

  <div class="pair">
    <TermSelect label={t("form.status")} terms={session.vocab.statuses} bind:value={fields.status} />
    <NumberField label={t("form.playsBefore")} bind:value={fields.playsBefore} max={99999} />
  </div>

  <NumberField label={t("form.bggRating")} bind:value={fields.bggRating} max={10} step={0.1} />

  <label class="check">
    <input type="checkbox" bind:checked={fields.forSale} />
    <span>{t("game.forSale")}</span>
  </label>

  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  <div class="actions">
    <button class="button primary" type="submit">{t("form.save")}</button>
  </div>
</form>
