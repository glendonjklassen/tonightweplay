<script lang="ts">
  import { t } from "../kit/i18n.svelte";
  import GameCard from "../parts/GameCard.svelte";
  import { WISHES } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";
  import { wish } from "../state/wish";

  const view = $derived(session.read({ op: "shelf", filter: WISHES }));

  let link = $state("");
  let problem = $state("");
  let box = $state<HTMLInputElement>();

  function add(text: string): void {
    problem = wish({ title: "", text, url: "" });
    if (!problem) link = "";
  }

  async function copied(): Promise<string> {
    try {
      return (await navigator.clipboard.readText()).trim();
    } catch {
      return "";
    }
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const text = link.trim() || (await copied());
    if (text) return add(text);
    problem = t("wishlist.link.paste");
    box?.focus();
  }

  function pasted(event: ClipboardEvent): void {
    const text = event.clipboardData?.getData("text").trim();
    if (!text) return;
    event.preventDefault();
    add(text);
  }

  function buy(id: string): void {
    session.write({ op: "buyGame", id, now: Date.now() });
    session.say(t("wishlist.bought"));
  }
</script>

<header class="bar">
  <h1>{t("wishlist.title")}</h1>
  {#if !session.viewing}<a class="button primary" href="#/new/wishlist">{t("wishlist.add")}</a>{/if}
</header>

{#if !session.viewing}
  <form class="quick" onsubmit={submit}>
    <label class="field">
      <span>{t("wishlist.link")}</span>
      <input
        bind:this={box}
        bind:value={link}
        onpaste={pasted}
        inputmode="url"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
      />
    </label>
    <button class="button primary" type="submit">{t("wishlist.link.add")}</button>
  </form>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
{/if}

{#if view && view.listed === 0}
  <section class="notice">
    <h2>{t("wishlist.empty.title")}</h2>
    <p class="faded">{t("wishlist.empty.body")}</p>
  </section>
{:else if view}
  <p class="count faded">{t("wishlist.count", { n: view.listed })}</p>
  <ul class="games">
    {#each view.rows as row (row.game.id)}
      <li class="wish">
        <GameCard game={row.game} />
        {#if !session.viewing}
          <button class="button" aria-label={t("wishlist.buy.named", { name: row.game.fields.name })} onclick={() => buy(row.game.id)}>
            {t("wishlist.buy")}
          </button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}
