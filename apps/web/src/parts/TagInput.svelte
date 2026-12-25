<script lang="ts">
  import type { Facet } from "../engine/wire.generated";
  import { t } from "../kit/i18n.svelte";

  let {
    label,
    hint,
    values = $bindable(),
    suggestions,
  }: { label: string; hint: string; values: string[]; suggestions: Facet[] } = $props();

  const uid = $props.id();
  let draft = $state("");

  function add(): void {
    const names = draft
      .split(",")
      .map((name) => name.trim())
      .filter((name) => name && !values.some((kept) => kept.toLowerCase() === name.toLowerCase()));
    if (names.length) values = [...values, ...names];
    draft = "";
  }

  function onKey(event: KeyboardEvent): void {
    if (event.key !== "Enter" && event.key !== ",") return;
    event.preventDefault();
    add();
  }
</script>

<div class="field">
  <label for={uid}>{label}</label>
  <ul class="tags">
    {#each values as name (name)}
      <li>
        {name}
        <button
          type="button"
          aria-label={t("tags.remove", { name })}
          onclick={() => (values = values.filter((kept) => kept !== name))}>×</button
        >
      </li>
    {/each}
  </ul>
  <div class="row">
    <input id={uid} list={`${uid}-list`} placeholder={hint} bind:value={draft} onkeydown={onKey} onblur={add} />
    <button type="button" class="button" onclick={add}>{t("tags.add")}</button>
  </div>
  <datalist id={`${uid}-list`}>
    {#each suggestions as facet (facet.name)}
      <option value={facet.name}></option>
    {/each}
  </datalist>
</div>
