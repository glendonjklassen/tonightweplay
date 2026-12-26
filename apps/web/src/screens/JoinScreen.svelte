<script lang="ts">
  import { t } from "../kit/i18n.svelte";
  import { go } from "../lib/route.svelte";
  import { session } from "../state/session.svelte";
  import { share } from "../state/share.svelte";

  let { code }: { code: string } = $props();

  async function join(): Promise<void> {
    if (!(await share.join(code))) return;
    session.say(t("share.joined"));
    go("/");
  }
</script>

<section class="notice">
  <h1>{t("share.join.title")}</h1>
  {#if share.available}
    <p class="faded">{t("share.join.body")}</p>
    {#if share.problem}<p class="problem" role="alert">{share.problem}</p>{/if}
    <div class="actions">
      <button class="button primary" disabled={share.busy} onclick={join}>{t("share.join.yes")}</button>
      <a class="button" href="#/">{t("common.cancel")}</a>
    </div>
  {:else}
    <p class="faded">{t("share.join.off")}</p>
  {/if}
</section>
