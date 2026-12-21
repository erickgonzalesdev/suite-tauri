<script lang="ts">
  import AppHost from "../../shared/AppHost.svelte";
  import Northline from "./Northline.svelte";
  import type { Command } from "$lib/keys";

  const tags = [{ key: "1", name: "sites", href: "/website-builder" }];
  const commands: Command[] = [
    { name: "theme", desc: ":theme light|dark|system" },
    { name: "help", desc: "Key help" },
  ];
</script>

<AppHost appId="website-builder" brand="Northline" root="/website-builder" {tags} {commands}>
  {#snippet page(path, go)}
    <Northline {path} {go} />
  {/snippet}
</AppHost>
