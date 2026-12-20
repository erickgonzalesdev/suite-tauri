<script lang="ts">
  import { onMount } from "svelte";
  import Lessorg from "./apps/Lessorg.svelte";
  import Northline from "./apps/Northline.svelte";
  import Trainer from "./apps/Trainer.svelte";
  import GridSynth from "./apps/GridSynth.svelte";
  import { api, type License } from "./lib/api";

  type Crumb = { name: string; href?: string };

  let path = $state(location.pathname);
  let license = $state<License | null>(null);
  let error = $state("");

  const crumbs = $derived(crumbsFor(path));

  function crumbsFor(current: string): Crumb[] {
    if (current === "/") return [];
    if (current === "/lessorg" || current.startsWith("/lessorg/")) return [{ name: "lessorg" }];
    if (current === "/website-builder" || current.startsWith("/website-builder/")) return [{ name: "Northline" }];
    if (current === "/trainer" || current.startsWith("/trainer/")) return [{ name: "trainer" }];
    if (current === "/grid-synth" || current.startsWith("/grid-synth/")) return [{ name: "grid-synth" }];
    return [{ name: "Not found" }];
  }

  function go(href: string, event?: MouseEvent) {
    if (event) {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
      event.preventDefault();
    }
    history.pushState({}, "", href);
    path = href;
    document.title = `${crumbsFor(href).at(-1)?.name || "suite"} · suite`;
  }

  async function load() {
    error = "";
    try {
      license = await api.license();
    } catch (err) {
      error = err instanceof Error ? err.message : "The suite did not answer.";
    }
    document.title = `${crumbs.at(-1)?.name || "suite"} · suite`;
  }

  onMount(() => {
    const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    document.documentElement.classList.toggle("dark", dark);
    const onPop = () => {
      path = location.pathname;
    };
    window.addEventListener("popstate", onPop);
    void load();
    return () => window.removeEventListener("popstate", onPop);
  });
</script>

<a class="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:bg-background focus:px-2 focus:py-1" href="#content">Skip to content</a>
<header class="border-b">
  <div class="mx-auto flex w-[min(72rem,calc(100%-2rem))] flex-wrap items-baseline gap-2 py-3">
    <a class="font-semibold no-underline" href="/" aria-current={path === "/" ? "page" : undefined} onclick={(event) => go("/", event)}>suite</a>
    {#if crumbs.length}
      <nav class="flex flex-wrap items-baseline gap-2" aria-label="Where you are">
        {#each crumbs as crumb}
          <span class="text-muted-foreground" aria-hidden="true">/</span>
          <span class="font-semibold" aria-current="page">{crumb.name}</span>
        {/each}
      </nav>
    {/if}
  </div>
</header>

<main id="content" class="mx-auto w-[min(72rem,calc(100%-2rem))] pb-16">
  {#if license && !license.allowed}
    <h1 class="mt-8 mb-4 text-xl font-semibold">License</h1>
    <p class="text-sm text-muted-foreground">{license.detail}</p>
  {:else if error}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Suite</h1>
    <p class="text-muted-foreground">{error}</p>
  {:else if path.startsWith("/lessorg")}
    <Lessorg {path} {go} />
  {:else if path.startsWith("/website-builder")}
    <Northline {path} {go} />
  {:else if path.startsWith("/trainer")}
    <Trainer />
  {:else if path.startsWith("/grid-synth")}
    <GridSynth {path} {go} />
  {:else if path === "/"}
    <h1 class="mt-8 mb-2 text-xl font-semibold">Suite</h1>
    <p class="mb-6 max-w-[66ch] text-sm text-muted-foreground">Desktop versions of the suite apps. Data stays on this machine.</p>
    <ul class="grid gap-3">
      <li><a class="font-medium no-underline" href="/lessorg" onclick={(event) => go("/lessorg", event)}>lessorg</a><p class="text-sm text-muted-foreground">Org outline wiki</p></li>
      <li><a class="font-medium no-underline" href="/website-builder" onclick={(event) => go("/website-builder", event)}>Northline</a><p class="text-sm text-muted-foreground">Sites and previews</p></li>
      <li><a class="font-medium no-underline" href="/trainer" onclick={(event) => go("/trainer", event)}>trainer</a><p class="text-sm text-muted-foreground">Vim, Emacs, ed, and Acme drills</p></li>
      <li><a class="font-medium no-underline" href="/grid-synth" onclick={(event) => go("/grid-synth", event)}>grid-synth</a><p class="text-sm text-muted-foreground">Pattern tracker and grid instrument</p></li>
    </ul>
  {:else}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not in this suite.</p>
  {/if}
</main>
