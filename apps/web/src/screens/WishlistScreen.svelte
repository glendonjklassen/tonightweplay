<script lang="ts">
  import { flip } from "svelte/animate";
  import { fly } from "svelte/transition";
  import { t } from "../kit/i18n.svelte";
  import GameCard from "../parts/GameCard.svelte";
  import { WISHES } from "../state/filter.svelte";
  import { session } from "../state/session.svelte";
  import { latest, wish } from "../state/wish.svelte";

  const LANDING_MS = 160;
  const MOVE_MS = 220;
  const BUZZ_MS = 10;
  const RISE_PX = -8;

  const view = $derived(session.read({ op: "shelf", filter: WISHES }));
  const still = window.matchMedia("(prefers-reduced-motion: reduce)");

  let link = $state("");
  let problem = $state("");
  let landing = $state(false);
  let box = $state<HTMLInputElement>();
  let timer = 0;

  $effect(() => () => clearTimeout(timer));

  function moving(): number {
    return still.matches ? 0 : MOVE_MS;
  }

  function add(text: string): void {
    landing = false;
    problem = wish({ title: "", text, url: "" });
    if (problem) return;
    link = "";
    box?.blur();
    navigator.vibrate?.(BUZZ_MS);
  }

  function land(text: string): void {
    link = text;
    problem = "";
    landing = true;
    clearTimeout(timer);
    timer = window.setTimeout(() => add(text), LANDING_MS);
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
    if (landing) return;
    const typed = link.trim();
    if (typed) return add(typed);
    const text = await copied();
    if (text) return land(text);
    problem = t("wishlist.link.paste");
    box?.focus();
  }

  function pasted(event: ClipboardEvent): void {
    const text = event.clipboardData?.getData("text").trim();
    if (!text) return;
    event.preventDefault();
    land(text);
  }

  function reveal(id: string): (row: HTMLElement) => void {
    return (row) => {
      if (id === latest.id) row.scrollIntoView({ block: "nearest", behavior: still.matches ? "auto" : "smooth" });
    };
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
        readonly={landing}
        aria-busy={landing}
        placeholder={t("wishlist.link.hint")}
        enterkeyhint="done"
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
      <li
        class={["wish", row.game.id === latest.id && "fresh"]}
        {@attach reveal(row.game.id)}
        animate:flip={{ duration: moving }}
        in:fly={{ y: RISE_PX, duration: moving() }}
      >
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
