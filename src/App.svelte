<script lang="ts">
  import { onMount, tick } from "svelte";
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
  let commandInput: HTMLInputElement | undefined = $state();
  let titleInput: HTMLInputElement | undefined = $state();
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
      titleInput?.focus();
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
    queueMicrotask(() => commandInput?.focus());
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

<a class="skip" href="#content">Skip to content</a>
<header class="site">
  <div class="wrap bar">
    <a class="wordmark" href="/" aria-current={path === "/" ? "page" : undefined} onclick={(event) => go("/", event)}>suite</a>
    {#if crumbs.length}
      <nav class="path" aria-label="Where you are">
        {#each crumbs as crumb}
          <span class="sep" aria-hidden="true">/</span>
          {#if crumb.href}
            <a href={crumb.href} onclick={(event) => go(crumb.href!, event)}>{crumb.name}</a>
          {:else}
            <span aria-current="page">{crumb.name}</span>
          {/if}
        {/each}
      </nav>
    {/if}
  </div>
</header>

<main id="content" class="wrap">
  {#if license && !license.allowed}
    <h1>License</h1>
    <p class="lead">{license.detail}</p>
  {:else if error}
    <h1>Suite</h1>
    <p class="empty">{error}</p>
  {:else if missing}
    <h1>Not found</h1>
    <p class="empty">That page is not in this suite.</p>
  {:else if path === "/"}
    <h1>Suite</h1>
    <p class="lead">Local tools. Notes stay in this machine's data directory.</p>
    <ul class="index">
      <li>
        <a href="/notes" onclick={(event) => go("/notes", event)}>Notes</a>
        <span class="meta">{notes.length} {notes.length === 1 ? "note" : "notes"}</span>
      </li>
    </ul>
  {:else if path === "/notes"}
    <h1>Notes</h1>
    <div class="row-actions">
      <button type="button" onclick={() => go("/notes/new")}>New</button>
    </div>
    {#if notes.length}
      <table>
        <thead><tr><th>Title</th><th>Updated</th></tr></thead>
        <tbody>
          {#each notes as item, index}
            <tr class={index === selected ? "selected" : undefined}>
              <td><a href={`/notes/${item.id}`} onclick={(event) => go(`/notes/${item.id}`, event)}>{item.title}</a></td>
              <td class="meta">{new Date(item.updated_at * 1000).toISOString().slice(0, 16).replace("T", " ")}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="empty">No notes yet.</p>
    {/if}
  {:else if editing}
    <form class="sheet" onsubmit={(event) => { event.preventDefault(); void save(); }}>
      <label class="sheet-label" for="title">Title</label>
      <input id="title" class="sheet-title" bind:this={titleInput} bind:value={title} placeholder="Title" />
      <label class="sheet-label" for="body">Note</label>
      <textarea id="body" class="sheet-body" bind:value={body} placeholder="Write"></textarea>
      <div class="row-actions">
        <button class="primary" type="submit">Save</button>
      </div>
    </form>
  {:else if note}
    <article class="sheet">
      <h1>{note.title}</h1>
      <p class="meta">{new Date(note.updated_at * 1000).toISOString().slice(0, 16).replace("T", " ")}</p>
      <div class="prose">{note.body}</div>
      <div class="row-actions">
        <button type="button" onclick={() => go(`/notes/${note!.id}/edit`)}>Edit</button>
        <button type="button" onclick={() => void removeSelected()}>Delete</button>
      </div>
    </article>
  {/if}

  {#if pendingDelete}
    <p class="help">Delete {pendingDelete.title}?</p>
    <div class="row-actions">
      <button type="button" onclick={() => void confirmDelete()}>Delete</button>
      <button type="button" onclick={() => (pendingDelete = null)}>Cancel</button>
    </div>
  {/if}
  {#if help}
    <p class="help">j k move · Enter open · n new · e edit · : command · Ctrl-S save · Esc close</p>
  {/if}
  {#if status}<p class="meta">{status}</p>{/if}
  {#if commandOpen}
    <form class="command" onsubmit={(event) => { event.preventDefault(); void runCommand(command); }}>
      <span>:</span>
      <input bind:this={commandInput} bind:value={command} aria-label="Command" />
    </form>
  {/if}
</main>

<style>
  .sheet-label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
  }
  .prose {
    max-width: 66ch;
    margin-top: var(--space-4);
    font-family: Georgia, "Times New Roman", Times, serif;
    font-size: 1.1875rem;
    line-height: 1.6;
    white-space: pre-wrap;
  }
  .row-actions button {
    padding-left: 0;
  }
  button.primary {
    background: var(--accent);
    color: var(--accent-fg);
    padding: 6px 12px;
  }
</style>
