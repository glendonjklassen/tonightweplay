<script lang="ts">
  import { t } from "../kit/i18n.svelte";
  import { timeText } from "../lib/format";
  import { session } from "../state/session.svelte";
  import { share } from "../state/share.svelte";

  let invite = $state("");

  const qr = $derived(share.code ? session.read({ op: "qrCode", text: share.link }) : null);

  async function start(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (await share.start(invite)) {
      invite = "";
      session.say(t("share.started"));
    }
  }

  async function sync(): Promise<void> {
    if (await share.sync()) session.say(t("share.synced"));
  }

  $effect(() => {
    if (share.code) void share.openReader();
  });

  async function copy(link: string): Promise<void> {
    await navigator.clipboard.writeText(link);
    session.say(t("share.copied"));
  }

  function leave(): void {
    share.leave();
    session.say(t("share.left"));
  }
</script>

{#if share.available}
  <section class="card form">
    <h2>{t("share.title")}</h2>
    <p class="faded">{t("share.explain")}</p>
    {#if share.code}
      <label class="field">
        <span>{t("share.link")}</span>
        <input readonly value={share.link} onfocus={(event) => event.currentTarget.select()} />
      </label>
      {#if qr}
        <svg
          class="qr"
          role="img"
          aria-label={t("share.qr")}
          viewBox={`${-qr.quiet} ${-qr.quiet} ${qr.size + 2 * qr.quiet} ${qr.size + 2 * qr.quiet}`}
          shape-rendering="crispEdges"
        >
          <rect x={-qr.quiet} y={-qr.quiet} width="100%" height="100%" fill="#ffffff" />
          <path d={qr.path} fill="#000000" />
        </svg>
      {/if}
      {#if share.readLink}
        <label class="field">
          <span>{t("share.read.link")}</span>
          <input readonly value={share.readLink} onfocus={(event) => event.currentTarget.select()} />
        </label>
        <p class="faded">{t("share.read.explain")}</p>
      {/if}
      <p class="faded">{share.syncedAt ? t("share.last", { time: timeText(share.syncedAt) }) : t("share.never")}</p>
      {#if share.problem}<p class="problem" role="alert">{share.problem}</p>{/if}
      <div class="actions">
        <button class="button primary" onclick={() => copy(share.link)}>{t("share.copy")}</button>
        {#if share.readLink}<button class="button" onclick={() => copy(share.readLink)}>{t("share.read.copy")}</button>{/if}
        <button class="button" disabled={share.busy} onclick={sync}>{t("share.sync")}</button>
        <button class="button" onclick={leave}>{t("share.leave")}</button>
      </div>
    {:else}
      <form class="form" onsubmit={start}>
        <label class="field">
          <span>{t("share.invite")}</span>
          <input bind:value={invite} required autocomplete="off" autocapitalize="off" spellcheck="false" />
        </label>
        {#if share.problem}<p class="problem" role="alert">{share.problem}</p>{/if}
        <div class="actions">
          <button class="button primary" type="submit" disabled={share.busy}>{t("share.start")}</button>
        </div>
      </form>
    {/if}
  </section>
{/if}
