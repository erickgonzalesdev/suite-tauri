<script lang="ts">
  import { onMount } from "svelte";
  import Shell from "./lib/Shell.svelte";
  import Lessorg from "./apps/Lessorg.svelte";
  import Northline from "./apps/Northline.svelte";
  import Trainer from "./apps/Trainer.svelte";
  import GridSynth from "./apps/GridSynth.svelte";
  import { api, type License } from "./lib/api";
  import type { Command } from "./lib/keys";

  const tags = [
    { key: "1", name: "suite", href: "/" },
    { key: "2", name: "lessorg", href: "/lessorg" },
    { key: "3", name: "northline", href: "/website-builder" },
    { key: "4", name: "trainer", href: "/trainer" },
    { key: "5", name: "grid-synth", href: "/grid-synth" },
  ];

  let path = $state(location.pathname);
  let license = $state<License | null>(null);
  let error = $state("");

  const commands: Command[] = [
    { name: "suite", desc: "Suite home", aliases: ["home"] },
    { name: "lessorg", desc: "Open lessorg" },
    { name: "northline", desc: "Open Northline", aliases: ["website-builder"] },
    { name: "trainer", desc: "Open trainer" },
    { name: "grid-synth", desc: "Open grid-synth" },
    { name: "theme", desc: ":theme light|dark|system" },
    { name: "help", desc: "Key help" },
  ];

  function go(href: string, event?: MouseEvent) {
    if (event) {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
      event.preventDefault();
    }
    history.pushState({}, "", href);
    path = href;
    document.title = `${path === "/" ? "suite" : path.split("/")[1]} · suite`;
  }

  function run(raw: string): string | void {
    const [cmd, arg] = raw.split(/\s+/, 2);
    const routes: Record<string, string> = {
      suite: "/",
      home: "/",
      lessorg: "/lessorg",
      northline: "/website-builder",
      "website-builder": "/website-builder",
      trainer: "/trainer",
      "grid-synth": "/grid-synth",
    };
    if (routes[cmd]) {
      go(routes[cmd]);
      return;
    }
    if (cmd === "theme" && (arg === "light" || arg === "dark" || arg === "system")) {
      localStorage.setItem("theme", arg);
      const dark = arg === "dark" || (arg === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
      document.documentElement.classList.toggle("dark", dark);
      return `theme ${arg}`;
    }
    if (cmd === "help") return "Press ? for keys.";
    return `unknown ${cmd}`;
  }

  async function load() {
    error = "";
    try {
      license = await api.license();
    } catch (err) {
      error = err instanceof Error ? err.message : "The suite did not answer.";
    }
    document.title = `${path === "/" ? "suite" : path.split("/")[1]} · suite`;
  }

  onMount(() => {
    const saved = localStorage.getItem("theme");
    const dark = saved === "dark" || ((saved !== "light") && window.matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.classList.toggle("dark", dark);
    const onPop = () => {
      path = location.pathname;
    };
    window.addEventListener("popstate", onPop);
    void load();
    return () => window.removeEventListener("popstate", onPop);
  });
</script>

<Shell brand="suite" {path} {tags} status="local" {commands} {go} {run}>
  {#if license && !license.allowed}
    <h1 class="mt-4 text-xl font-semibold">License</h1>
    <p class="text-sm text-muted-foreground">{license.detail}</p>
  {:else if error}
    <h1 class="mt-4 text-xl font-semibold">Suite</h1>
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
    <h1 class="mt-2 mb-3 text-xl font-semibold">Suite</h1>
    <button class="nav-row" data-nav type="button" onclick={() => go("/lessorg")}><span>lessorg</span><span class="text-muted-foreground">Org outline</span></button>
    <button class="nav-row" data-nav type="button" onclick={() => go("/website-builder")}><span>Northline</span><span class="text-muted-foreground">Sites, source, preview</span></button>
    <button class="nav-row" data-nav type="button" onclick={() => go("/trainer")}><span>trainer</span><span class="text-muted-foreground">Editor drills</span></button>
    <button class="nav-row" data-nav type="button" onclick={() => go("/grid-synth")}><span>grid-synth</span><span class="text-muted-foreground">Pattern tracker</span></button>
  {:else}
    <h1 class="mt-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not in this suite.</p>
  {/if}
</Shell>
