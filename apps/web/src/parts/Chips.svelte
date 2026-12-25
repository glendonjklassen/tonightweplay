<script lang="ts">
  import type { WireTerm } from "../engine/wire.generated";

  let {
    label,
    terms,
    value = $bindable(""),
    values = $bindable([]),
    many = false,
    unset = "",
  }: {
    label: string;
    terms: WireTerm[];
    value?: string;
    values?: string[];
    many?: boolean;
    unset?: string;
  } = $props();

  const on = (token: string): boolean => (many ? values.includes(token) : value === token);

  function pick(token: string): void {
    if (!many) value = token;
    else values = values.includes(token) ? values.filter((kept) => kept !== token) : [...values, token];
  }
</script>

<fieldset class="chips">
  <legend>{label}</legend>
  {#if unset && !many}
    <button type="button" class="chip" aria-pressed={value === ""} onclick={() => pick("")}>{unset}</button>
  {/if}
  {#each terms as term (term.token)}
    <button type="button" class="chip" aria-pressed={on(term.token)} onclick={() => pick(term.token)}>
      {term.label}
    </button>
  {/each}
</fieldset>
