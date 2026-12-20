<script lang="ts">
  import { onMount, tick } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import * as Table from "$lib/components/ui/table/index.js";
  import { api, type License, type Note } from "./lib/api";

  type Crumb = { name: string; href?: string };

  let path = $state(location.pathname);
  let license = $state<License | null>(null);
  let notes = $state<Note[]>([]);
  let note = $state<Note | null>(null);
  let title = $state("");
  let body = $state("");
  let selected = $state(0);
  let commandOpen = $state(false);
  let command = $state("");
  let help = $state(false);
  let error = $state("");
  let missing = $state(false);
  let status = $state("");
  let pendingDelete = $state<Note | null>(null);

  const editing = $derived(path === "/notes/new" || path.endsWith("/edit"));
  const crumbs = $derived(crumbsFor(path, note?.title));

  function crumbsFor(current: string, noteTitle?: string): Crumb[] {
    if (current === "/") return [];
    if (current === "/notes") return [{ name: "Notes" }];
    if (current === "/notes/new") return [{ name: "Notes", href: "/notes" }, { name: "New" }];
    if (current.startsWith("/notes/") && current.endsWith("/edit")) {
      const id = current.slice(7, -5);
      return [
        { name: "Notes", href: "/notes" },
        { name: noteTitle || id, href: `/notes/${id}` },
        { name: "Edit" },
      ];
    }
    if (current.startsWith("/notes/")) return [{ name: "Notes", href: "/notes" }, { name: noteTitle || current.slice(7) }];
    return [{ name: "Not found" }];
  }

  function go(href: string, event?: MouseEvent) {
    if (event) {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
      event.preventDefault();
    }
    history.pushState({}, "", href);
    path = href;
    void load();
  }

  async function load() {
    error = "";
    missing = false;
    status = "";
    try {
      license = await api.license();
      if (!license.allowed) return;
      if (path === "/" || path === "/notes") {
        notes = await api.notes();
        if (selected >= notes.length) selected = Math.max(0, notes.length - 1);
        note = null;
      } else if (path === "/notes/new") {
        note = null;
        title = "";
        body = "";
      } else if (path.startsWith("/notes/")) {
        const id = path.replace(/^\/notes\//, "").replace(/\/edit$/, "");
        try {
          note = await api.note(id);
          title = note.title;
          body = note.body;
        } catch {
          missing = true;
          note = null;
        }
      } else {
        missing = true;
      }
    } catch (err) {
      error = err instanceof Error ? err.message : "The suite did not answer.";
    }
    document.title = `${crumbs.at(-1)?.name || "suite"} · suite`;
    if (editing) {
      await tick();
      document.getElementById("title")?.focus();
    }
  }

  async function save() {
    try {
      if (path === "/notes/new") {
        const created = await api.create(title, body);
        go(`/notes/${created.id}`);
      } else if (note) {
        note = await api.save(note.id, title, body);
        status = "Saved";
        go(`/notes/${note.id}`);
      }
    } catch {
      error = "The note could not be saved.";
    }
  }

  async function removeSelected() {
    const current = path.startsWith("/notes/") && path !== "/notes/new" ? note : notes[selected];
    if (!current) return;
    pendingDelete = current;
  }

  async function confirmDelete() {
    if (!pendingDelete) return;
    await api.remove(pendingDelete.id);
    pendingDelete = null;
    go("/notes");
  }

  function openCommand() {
    commandOpen = true;
    command = "";
    queueMicrotask(() => document.getElementById("command")?.focus());
  }

  async function runCommand(raw: string) {
    const [name, ...rest] = raw.trim().split(/\s+/);
    const arg = rest.join(" ");
    commandOpen = false;
    if (!name) return;
    if (name === "notes" || name === "n") go("/notes");
    else if (name === "new") go("/notes/new");
    else if (name === "open" && arg) {
      const found = notes.find((item) => item.id === arg || item.title.toLowerCase() === arg.toLowerCase());
      if (found) go(`/notes/${found.id}`);
      else status = "No note with that name.";
    } else if (name === "save") await save();
    else if (name === "delete") await removeSelected();
    else if (name === "back") history.back();
    else if (name === "help") help = !help;
    else status = `Unknown command: ${name}`;
  }

  function onKey(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    const typing = target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA");
    if (event.key === "Escape") {
      commandOpen = false;
      help = false;
      pendingDelete = null;
      return;
    }
    if (pendingDelete) {
      if (event.key === "Enter") {
        event.preventDefault();
        void confirmDelete();
      }
      return;
    }
    if (commandOpen) return;
    if (event.key === ":" && !typing) {
      event.preventDefault();
      openCommand();
      return;
    }
    if (event.key === "?" && !typing) {
      event.preventDefault();
      help = !help;
      return;
    }
    if (typing) {
      if ((event.metaKey || event.ctrlKey) && event.key === "s") {
        event.preventDefault();
        void save();
      }
      return;
    }
    if (path === "/notes" || path === "/") {
      if (event.key === "j") selected = Math.min(notes.length - 1, selected + 1);
      if (event.key === "k") selected = Math.max(0, selected - 1);
      if (event.key === "Enter" && notes[selected]) go(path === "/" ? "/notes" : `/notes/${notes[selected].id}`);
      if (event.key === "n") go("/notes/new");
    } else if (note && !editing && event.key === "e") {
      go(`/notes/${note.id}/edit`);
    }
  }

  onMount(() => {
    const onPop = () => {
      path = location.pathname;
      void load();
    };
    window.addEventListener("popstate", onPop);
    window.addEventListener("keydown", onKey);
    void load();
    return () => {
      window.removeEventListener("popstate", onPop);
      window.removeEventListener("keydown", onKey);
    };
  });
</script>

<a class="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:bg-background focus:px-2 focus:py-1" href="#content">Skip to content</a>
<header class="border-b">
  <div class="mx-auto flex w-[min(46rem,calc(100%-2rem))] flex-wrap items-baseline gap-2 py-3">
    <a class="font-semibold no-underline" href="/" aria-current={path === "/" ? "page" : undefined} onclick={(event) => go("/", event)}>suite</a>
    {#if crumbs.length}
      <nav class="flex flex-wrap items-baseline gap-2" aria-label="Where you are">
        {#each crumbs as crumb}
          <span class="text-muted-foreground" aria-hidden="true">/</span>
          {#if crumb.href}
            <a class="text-muted-foreground no-underline hover:text-foreground" href={crumb.href} onclick={(event) => go(crumb.href!, event)}>{crumb.name}</a>
          {:else}
            <span class="font-semibold" aria-current="page">{crumb.name}</span>
          {/if}
        {/each}
      </nav>
    {/if}
  </div>
</header>

<main id="content" class="mx-auto w-[min(46rem,calc(100%-2rem))] pb-16">
  {#if license && !license.allowed}
    <h1 class="mt-8 mb-4 text-xl font-semibold">License</h1>
    <p class="text-sm text-muted-foreground">{license.detail}</p>
  {:else if error}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Suite</h1>
    <p class="text-muted-foreground">{error}</p>
  {:else if missing}
    <h1 class="mt-8 mb-4 text-xl font-semibold">Not found</h1>
    <p class="text-muted-foreground">That page is not in this suite.</p>
  {:else if path === "/"}
    <h1 class="mt-8 mb-2 text-xl font-semibold">Suite</h1>
    <p class="mb-6 max-w-[66ch] text-sm text-muted-foreground">Local tools. Notes stay in this machine's data directory.</p>
    <a class="block no-underline" href="/notes" onclick={(event) => go("/notes", event)}>
      <span class="font-medium">Notes</span>
      <span class="mt-1 block text-sm text-muted-foreground">{notes.length} {notes.length === 1 ? "note" : "notes"}</span>
    </a>
  {:else if path === "/notes"}
    <div class="mt-8 mb-4 flex items-baseline justify-between gap-3">
      <h1 class="text-xl font-semibold">Notes</h1>
      <Button size="sm" onclick={() => go("/notes/new")}>New</Button>
    </div>
    {#if notes.length}
      <Table.Root>
        <Table.Header>
          <Table.Row>
            <Table.Head>Title</Table.Head>
            <Table.Head>Updated</Table.Head>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {#each notes as item, index}
            <Table.Row class={index === selected ? "bg-muted" : undefined}>
              <Table.Cell><a href={`/notes/${item.id}`} onclick={(event) => go(`/notes/${item.id}`, event)}>{item.title}</a></Table.Cell>
              <Table.Cell class="text-muted-foreground">{new Date(item.updated_at * 1000).toISOString().slice(0, 16).replace("T", " ")}</Table.Cell>
            </Table.Row>
          {/each}
        </Table.Body>
      </Table.Root>
    {:else}
      <p class="text-muted-foreground">No notes yet.</p>
    {/if}
  {:else if editing}
    <form class="mt-8 grid gap-3" onsubmit={(event) => { event.preventDefault(); void save(); }}>
      <label class="sr-only" for="title">Title</label>
      <Input id="title" bind:value={title} placeholder="Title" />
      <label class="sr-only" for="body">Note</label>
      <Textarea id="body" class="min-h-64 font-serif text-base" bind:value={body} placeholder="Write" />
      <div>
        <Button type="submit">Save</Button>
      </div>
    </form>
  {:else if note}
    <article class="mt-8">
      <h1 class="text-xl font-semibold">{note.title}</h1>
      <p class="mt-1 text-sm text-muted-foreground">{new Date(note.updated_at * 1000).toISOString().slice(0, 16).replace("T", " ")}</p>
      <div class="mt-4 max-w-[66ch] font-serif text-lg leading-relaxed whitespace-pre-wrap">{note.body}</div>
      <div class="mt-6 flex gap-2">
        <Button variant="outline" onclick={() => go(`/notes/${note!.id}/edit`)}>Edit</Button>
        <Button variant="outline" onclick={() => void removeSelected()}>Delete</Button>
      </div>
    </article>
  {/if}

  {#if pendingDelete}
    <p class="mt-6 text-sm">Delete {pendingDelete.title}?</p>
    <div class="mt-2 flex gap-2">
      <Button size="sm" onclick={() => void confirmDelete()}>Delete</Button>
      <Button size="sm" variant="outline" onclick={() => (pendingDelete = null)}>Cancel</Button>
    </div>
  {/if}
  {#if help}
    <p class="mt-6 text-sm text-muted-foreground">j k move · Enter open · n new · e edit · : command · Ctrl-S save · Esc close</p>
  {/if}
  {#if status}<p class="mt-4 text-sm text-muted-foreground">{status}</p>{/if}
  {#if commandOpen}
    <form class="mt-6 flex items-center gap-2" onsubmit={(event) => { event.preventDefault(); void runCommand(command); }}>
      <span>:</span>
      <Input id="command" bind:value={command} aria-label="Command" />
    </form>
  {/if}
</main>
