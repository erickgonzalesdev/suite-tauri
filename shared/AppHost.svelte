<script lang="ts">
  import { onMount } from "svelte";
  import Shell from "./lib/Shell.svelte";
  import { api, type License } from "./lib/api";
  import type { Command } from "./lib/keys";

  let {
    appId,
    brand,
    root,
    tags,
    commands,
    onCommand,
    page,
  }: {
    appId: string;
    brand: string;
    root: string;
    tags: { key: string; name: string; href: string }[];
    commands: Command[];
    onCommand?: (cmd: string, arg: string | undefined, go: (href: string) => void) => boolean;
    page: import("svelte").Snippet<[string, (href: string, event?: MouseEvent) => void]>;
  } = $props();

  let path = $state(location.pathname);
  let license = $state<License | null>(null);
  let error = $state("");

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
    if (onCommand?.(cmd, arg, go)) return;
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
    return current === root || current.startsWith(`${root}/`);
  }

  async function load() {
    error = "";
    try {
      license = await api.license();
      const host = await api.host();
      if (host.id !== appId) {
        error = "This window is not serving this app.";
        return;
      }
      if (path === "/") {
        history.replaceState({}, "", root);
        path = root;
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
  {:else if belongs(path)}
    {@render page(path, go)}
  {:else}
    <h1 class="mt-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not in this app.</p>
  {/if}
</Shell>
