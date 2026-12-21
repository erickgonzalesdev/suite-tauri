<script lang="ts">
  import AppHost from "../../shared/AppHost.svelte";
  import Trainer from "./Trainer.svelte";
  import type { Command } from "$lib/keys";

  const tags = [{ key: "1", name: "trainer", href: "/trainer" }];
  const commands: Command[] = [
    { name: "theme", desc: ":theme light|dark|system" },
    { name: "help", desc: "Key help" },
  ];
</script>

<AppHost appId="trainer" brand="trainer" root="/trainer" {tags} {commands}>
  {#snippet page()}
    <Trainer />
  {/snippet}
</AppHost>
