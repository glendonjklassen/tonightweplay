<script lang="ts">
  let {
    label,
    value = $bindable(),
    max = 999,
    step = 1,
  }: { label: string; value: number; max?: number; step?: number } = $props();

  const whole = $derived(Number.isInteger(step));

  function take(event: Event & { currentTarget: HTMLInputElement }): void {
    const typed = Number.parseFloat(event.currentTarget.value);
    const kept = whole ? Math.trunc(typed) : typed;
    value = Number.isFinite(kept) ? Math.min(Math.max(kept, 0), max) : 0;
  }
</script>

<label class="field">
  <span>{label}</span>
  <input type="number" inputmode={whole ? "numeric" : "decimal"} min="0" {max} {step} value={value || ""} oninput={take} />
</label>
