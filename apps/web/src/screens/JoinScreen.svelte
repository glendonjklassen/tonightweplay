<script lang="ts">
  import { t } from "../kit/i18n.svelte";
  import { go } from "../lib/route.svelte";
  import { session } from "../state/session.svelte";
  import { share } from "../state/share.svelte";

  let { code, reading = false }: { code: string; reading?: boolean } = $props();

  const WORDS = {
    join: { title: "share.join.title", body: "share.join.body", yes: "share.join.yes", done: "share.joined" },
    view: { title: "view.open.title", body: "view.open.body", yes: "view.open.yes", done: "view.opened" },
  };
  const words = $derived(reading ? WORDS.view : WORDS.join);
  let busy = $state(false);

  async function open(): Promise<void> {
    busy = true;
    const opened = await (reading ? share.view(code) : share.join(code));
    busy = false;
    if (!opened) return;
    session.say(t(words.done));
    go("/");
  }
</script>

<section class="notice">
  <h1>{t(words.title)}</h1>
  {#if share.available}
    <p class="faded">{t(words.body)}</p>
    {#if share.problem}<p class="problem" role="alert">{share.problem}</p>{/if}
    <div class="actions">
      <button class="button primary" disabled={busy || share.busy} onclick={open}>{t(words.yes)}</button>
      <a class="button" href="#/">{t("common.cancel")}</a>
    </div>
  {:else}
    <p class="faded">{t("share.join.off")}</p>
  {/if}
</section>
