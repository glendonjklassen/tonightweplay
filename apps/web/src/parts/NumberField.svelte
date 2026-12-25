<script lang="ts">
  let {
    label,
    value = $bindable(),
    max = 999,
  }: { label: string; value: number; max?: number } = $props();

  function take(event: Event & { currentTarget: HTMLInputElement }): void {
    const typed = Number.parseInt(event.currentTarget.value, 10);
    value = Number.isFinite(typed) ? Math.min(Math.max(typed, 0), max) : 0;
  }
</script>

<label class="field">
  <span>{label}</span>
  <input type="number" inputmode="numeric" min="0" {max} value={value || ""} oninput={take} />
</label>
