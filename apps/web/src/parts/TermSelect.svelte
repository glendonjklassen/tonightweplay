<script lang="ts">
  import type { WireTerm } from "../engine/wire.generated";

  let {
    label,
    terms,
    value = $bindable(),
    unset = "",
  }: { label: string; terms: WireTerm[]; value: string; unset?: string } = $props();
</script>

<label class="field">
  <span>{label}</span>
  <select bind:value>
    {#if unset}<option value="">{unset}</option>{/if}
    {#each terms as term (term.token)}
      <option value={term.token}>{term.label}</option>
    {/each}
  </select>
</label>
