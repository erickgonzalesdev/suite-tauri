<script lang="ts">
  import AppHost from "../../shared/AppHost.svelte";
  import GridSynth from "./GridSynth.svelte";
  import type { Command } from "$lib/keys";

  const tags = [
    { key: "1", name: "pattern", href: "/grid-synth" },
    { key: "2", name: "instrument", href: "/grid-synth/instrument" },
    { key: "3", name: "order", href: "/grid-synth/order" },
    { key: "4", name: "songs", href: "/grid-synth/songs" },
  ];
  const commands: Command[] = [
    { name: "pattern", desc: "Pattern" },
    { name: "instrument", desc: "Instrument" },
    { name: "order", desc: "Order" },
    { name: "songs", desc: "Songs" },
    { name: "theme", desc: ":theme light|dark|system" },
    { name: "help", desc: "Key help" },
  ];

  function onCommand(cmd: string, _arg: string | undefined, go: (href: string) => void) {
    if (cmd === "pattern" || cmd === "songs" || cmd === "instrument" || cmd === "order") {
      go(cmd === "pattern" ? "/grid-synth" : `/grid-synth/${cmd}`);
      return true;
    }
    return false;
  }
</script>

<AppHost appId="grid-synth" brand="grid-synth" root="/grid-synth" {tags} {commands} {onCommand}>
  {#snippet page(path, go)}
    <GridSynth {path} {go} />
  {/snippet}
</AppHost>
