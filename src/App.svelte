<script lang="ts">
  import { onMount } from "svelte";
  import Shell from "./lib/Shell.svelte";
  import Lessorg from "./apps/Lessorg.svelte";
  import Northline from "./apps/Northline.svelte";
  import Trainer from "./apps/Trainer.svelte";
  import GridSynth from "./apps/GridSynth.svelte";
  import { api, type License } from "./lib/api";
  import type { Command } from "./lib/keys";

  const roots: Record<string, string> = {
    lessorg: "/lessorg",
    "website-builder": "/website-builder",
    trainer: "/trainer",
    "grid-synth": "/grid-synth",
  };

  let path = $state(location.pathname);
  let license = $state<License | null>(null);
  let error = $state("");
  let appId = $state("");

  const brand = $derived(appId === "website-builder" ? "Northline" : appId || "app");
  const tags = $derived.by(() => {
    if (appId === "grid-synth") {
      return [
        { key: "1", name: "pattern", href: "/grid-synth" },
        { key: "2", name: "instrument", href: "/grid-synth/instrument" },
        { key: "3", name: "order", href: "/grid-synth/order" },
        { key: "4", name: "songs", href: "/grid-synth/songs" },
      ];
    }
    if (appId === "lessorg") {
      return [
        { key: "1", name: "outline", href: "/lessorg" },
        { key: "2", name: "tags", href: "/lessorg/tags" },
      ];
    }
    if (appId === "website-builder") return [{ key: "1", name: "sites", href: "/website-builder" }];
    if (appId === "trainer") return [{ key: "1", name: "trainer", href: "/trainer" }];
    return [];
  });
  const commands = $derived.by((): Command[] => {
    const list: Command[] = [
      { name: "theme", desc: ":theme light|dark|system" },
      { name: "help", desc: "Key help" },
    ];
    if (appId === "grid-synth") {
      list.unshift(
        { name: "pattern", desc: "Pattern" },
        { name: "instrument", desc: "Instrument" },
        { name: "order", desc: "Order" },
        { name: "songs", desc: "Songs" },
      );
    }
    return list;
  });

  function go(href: string, event?: MouseEvent) {
    if (event) {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
      event.preventDefault();
    }
    history.pushState({}, "", href);
    path = href;
    document.title = `${brand} · ${path}`;
  }

  function run(raw: string): string | void {
    const [cmd, arg] = raw.split(/\s+/, 2);
    if (appId === "grid-synth" && (cmd === "pattern" || cmd === "songs" || cmd === "instrument" || cmd === "order")) {
      go(cmd === "pattern" ? "/grid-synth" : `/grid-synth/${cmd}`);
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

  function belongs(current: string) {
    const root = roots[appId];
    return Boolean(root) && (current === root || current.startsWith(`${root}/`));
  }

  async function load() {
    error = "";
    try {
      license = await api.license();
      const host = await api.host();
      appId = host.id;
      if (path === "/" && roots[appId]) {
        history.replaceState({}, "", roots[appId]);
        path = roots[appId];
      }
    } catch (err) {
      error = err instanceof Error ? err.message : "The app did not answer.";
    }
    document.title = brand;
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

<Shell {brand} {path} {tags} status="local" {commands} {go} {run}>
  {#if license && !license.allowed}
    <h1 class="mt-4 text-xl font-semibold">License</h1>
    <p class="text-sm text-muted-foreground">{license.detail}</p>
  {:else if error}
    <h1 class="mt-4 text-xl font-semibold">{brand}</h1>
    <p class="text-muted-foreground">{error}</p>
  {:else if appId === "lessorg" && belongs(path)}
    <Lessorg {path} {go} />
  {:else if appId === "website-builder" && belongs(path)}
    <Northline {path} {go} />
  {:else if appId === "trainer" && belongs(path)}
    <Trainer />
  {:else if appId === "grid-synth" && belongs(path)}
    <GridSynth {path} {go} />
  {:else if appId}
    <h1 class="mt-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not in this app.</p>
  {/if}
</Shell>
