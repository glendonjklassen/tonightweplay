<script lang="ts">
  import type { WireTheme } from "../engine/wire.generated";
  import { lang, plural, t } from "../kit/i18n.svelte";
  import { backupFile, canShare, download, share } from "../lib/backupFile";
  import { dayText, today } from "../lib/format";
  import { EVERYTHING } from "../state/filter.svelte";
  import { session, wordFault } from "../state/session.svelte";
  import SharePanel from "../parts/SharePanel.svelte";

  const LAST_BACKUP = "tonightweplay:lastBackup";

  const view = $derived(session.read({ op: "shelf", filter: EVERYTHING }));
  const sharing = canShare(backupFile("{}", today()));

  let lastBackup = $state(localStorage.getItem(LAST_BACKUP) ?? "");
  let picked = $state<{ name: string; doc: string } | null>(null);
  let replacing = $state(false);
  let chooser = $state<HTMLInputElement>();
  let picker = $state<HTMLDialogElement>();

  function swatch(theme: WireTheme): string {
    return Object.entries(theme.colours)
      .map(([role, hex]) => `--${role}:${hex}`)
      .join(";");
  }

  function made(): void {
    lastBackup = today();
    localStorage.setItem(LAST_BACKUP, lastBackup);
    session.say(t("backup.saved"));
  }

  async function backUp(send: boolean): Promise<void> {
    try {
      const exported = session.read({ op: "export" });
      if (!exported) return;
      const file = backupFile(exported.doc, today());
      if (!send) download(file);
      else if (!(await share(file, t("app.name")))) return;
      made();
    } catch (error) {
      session.say(t("backup.failed", { reason: wordFault(error) }));
    }
  }

  async function choose(event: Event & { currentTarget: HTMLInputElement }): Promise<void> {
    const file = event.currentTarget.files?.[0];
    replacing = false;
    picked = file ? { name: file.name, doc: await file.text() } : null;
  }

  function restore(mode: "merge" | "replace"): void {
    if (!picked) return;
    try {
      const done = session.write({ op: "restore", doc: picked.doc, mode });
      session.say(
        mode === "merge"
          ? t("restore.merged", { added: done.gamesAdded, updated: done.gamesUpdated, removed: done.gamesRemoved })
          : t("restore.replaced", { games: plural("count.games", done.games) }),
      );
    } catch (error) {
      session.say(wordFault(error));
    }
    picked = null;
    replacing = false;
    if (chooser) chooser.value = "";
  }
</script>

<header class="bar">
  <h1>{t("settings.title")}</h1>
</header>

<section class="card form">
  <h2>{t("settings.theme")}</h2>
  <div class="bar">
    <span>{t(`theme.${session.themeChoice}`)}</span>
    <button class="button" onclick={() => picker?.showModal()}>{t("settings.theme.change")}</button>
  </div>
  <dialog class="sheet" bind:this={picker} aria-label={t("settings.theme")}>
    <header class="bar">
      <h2>{t("settings.theme")}</h2>
      <button class="button" onclick={() => picker?.close()}>{t("common.close")}</button>
    </header>
    <div class="themes">
      <button class="theme" aria-pressed={session.themeChoice === session.themes.system} onclick={() => session.setTheme(session.themes.system)}>
        <span class="swatch split"></span>
        <span>{t("theme.system")}</span>
      </button>
      {#each session.themes.themes as theme (theme.token)}
        <button class="theme" aria-pressed={session.themeChoice === theme.token} onclick={() => session.setTheme(theme.token)}>
          <span class="swatch" style={swatch(theme)}><i></i><i></i><i></i></span>
          <span>{t(`theme.${theme.token}`)}</span>
        </button>
      {/each}
    </div>
  </dialog>

  {#if session.languages.length > 1}
    <label class="field">
      <span>{t("settings.language")}</span>
      <select value={lang()} onchange={(event) => session.setLanguage(event.currentTarget.value)}>
        {#each session.languages as language (language.code)}
          <option value={language.code}>{language.endonym}</option>
        {/each}
      </select>
    </label>
  {/if}
</section>

{#if !session.viewing}
  <SharePanel />

  <section class="card form">
    <h2>{t("backup.title")}</h2>
    <p class="faded">{t("backup.explain")}</p>
    {#if view}
      <p>{t("backup.summary", { games: plural("count.games", view.total), plays: plural("count.plays", view.plays) })}</p>
    {/if}
    <p class="faded">{lastBackup ? t("backup.last", { day: dayText(lastBackup) }) : t("backup.never")}</p>
    <div class="actions">
      {#if sharing}<button class="button primary" onclick={() => backUp(true)}>{t("backup.send")}</button>{/if}
      <button class={["button", !sharing && "primary"]} onclick={() => backUp(false)}>{t("backup.download")}</button>
    </div>
  </section>

  <section class="card form">
    <h2>{t("restore.title")}</h2>
    <label class="field">
      <span>{t("restore.choose")}</span>
      <input type="file" accept=".json,application/json,text/plain" bind:this={chooser} onchange={choose} />
    </label>
    {#if picked}
      <p class="faded">{t("restore.merge.hint")}</p>
      {#if replacing}
        <p>{t("restore.replace.confirm")}</p>
        <div class="actions">
          <button class="button danger" onclick={() => restore("replace")}>{t("restore.replace.yes")}</button>
          <button class="button" onclick={() => (replacing = false)}>{t("common.cancel")}</button>
        </div>
      {:else}
        <div class="actions">
          <button class="button primary" onclick={() => restore("merge")}>{t("restore.merge")}</button>
          <button class="button" onclick={() => (replacing = true)}>{t("restore.replace")}</button>
        </div>
      {/if}
    {/if}
  </section>
{/if}

<p class="faded version">{t("about.version", { version: __APP_VERSION__ })}</p>
