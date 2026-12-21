<script lang="ts">
  import AppHost from "../../shared/AppHost.svelte";
  import Lessorg from "./Lessorg.svelte";
  import type { Command } from "$lib/keys";

  const tags = [
    { key: "1", name: "outline", href: "/lessorg" },
    { key: "2", name: "tags", href: "/lessorg/tags" },
  ];
  const commands: Command[] = [
    { name: "theme", desc: ":theme light|dark|system" },
    { name: "help", desc: "Key help" },
  ];
</script>

<AppHost appId="lessorg" brand="lessorg" root="/lessorg" {tags} {commands}>
  {#snippet page(path, go)}
    <Lessorg {path} {go} />
  {/snippet}
</AppHost>
