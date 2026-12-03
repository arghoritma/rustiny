<script lang="ts">
  import { api, form, type Note, type Todo, type User } from "./lib/api";
  import Auth from "./lib/Auth.svelte";

  let path = window.location.pathname;
  let user: User | null = null;
  let todos: Todo[] = [];
  let notes: Note[] = [];
  let title = "";
  let body = "";
  let error = "";

  async function load() {
    try { user = await api<User>("/api/session"); } catch { user = null; }
    if (path === "/todos" && user) todos = await api<Todo[]>("/api/todos");
    if (path === "/notes" && user) notes = await api<Note[]>("/api/notes");
  }
  void load();

  function go(next: string) { history.pushState({}, "", next); path = next; error = ""; void load(); }
  window.addEventListener("popstate", () => { path = window.location.pathname; void load(); });

  async function submit(event: SubmitEvent, endpoint: string) {
    event.preventDefault(); error = "";
    try { await form(endpoint, Object.fromEntries(new FormData(event.currentTarget as HTMLFormElement)) as Record<string, string>); await load(); }
    catch (reason) { error = reason instanceof Error ? reason.message : "Something went wrong."; }
  }
  async function addTodo() { if (!title.trim()) return; await form("/todos", { title }); title = ""; await load(); }
  async function addNote() { if (!title.trim()) return; await form("/notes", { title, body }); title = body = ""; await load(); }
  async function logout() { await form("/logout"); user = null; go("/"); }
</script>

<svelte:head><title>{path === "/" ? "Rustiny - calm momentum" : `${path.slice(1)} - Rustiny`}</title></svelte:head>

<div class="site-shell">
  <header class="topbar">
    <a class="brand" href="/" on:click|preventDefault={() => go("/")} aria-label="Rustiny home">
      <span class="brand-mark">R</span><span>rustiny</span>
    </a>
    <nav>
      {#if user}
        <a href="/todos" class:active={path === "/todos"} on:click|preventDefault={() => go("/todos")}>Today</a>
        <a href="/notes" class:active={path === "/notes"} on:click|preventDefault={() => go("/notes")}>Notes</a>
        <button class="account" on:click={logout} title="Log out">{user.email.slice(0, 1).toUpperCase()}</button>
      {:else}
        <a href="/login" on:click|preventDefault={() => go("/login")}>Sign in</a>
        <a class="nav-cta" href="/register" on:click|preventDefault={() => go("/register")}>Start free</a>
      {/if}
    </nav>
  </header>

  <main>
    {#if error}<p class="error" role="alert">{error}</p>{/if}

    {#if path === "/"}
      <section class="hero hero-next">
        <div class="hero-copy">
          <p class="eyebrow"><span></span> THE PRIVATE WORKSPACE</p>
          <h1>Work with<br /><em>quiet confidence.</em></h1>
          <p class="lede">A refined personal command center for focus, ideas, and the work that moves your day forward.</p>
          <div class="hero-actions"><button on:click={() => go(user ? "/todos" : "/register")}>{user ? "Open workspace" : "Create your space"} <span>→</span></button><a href="#approach">Explore the system</a></div>
          <div class="proof"><span class="proof-avatars"><i>J</i><i>M</i><i>A</i></span><p><strong>Designed for clarity.</strong><br />Private by default. Fast by nature.</p></div>
        </div>
        <div class="hero-art hero-product" aria-hidden="true"><div class="product-top"><span class="mini-logo">R</span><span>My workspace</span><b>•••</b></div><div class="product-body"><aside><small>OVERVIEW</small><strong>Today</strong><span>Notes</span><span>Archive</span><div></div><small>SPACE</small><span class="side-user"><i></i> Personal</span></aside><section class="product-main"><div class="product-heading"><div><small>THURSDAY, 03 DEC</small><h2>A good day<br />starts small.</h2></div><button>+ New task</button></div><div class="progress"><div><small>DAILY RHYTHM</small><b>2 of 4 complete</b></div><span><i></i><i></i><i></i><i></i></span></div><article class="preview-task"><i>✓</i><div><b>Review project direction</b><small>Deep work · 45 min</small></div><em>09:30</em></article><article class="preview-task"><i></i><div><b>Send the weekly note</b><small>Communication · 15 min</small></div><em>11:00</em></article></section></div><div class="floating-note"><small>QUICK NOTE</small><b>Protect your attention.</b><span>— a useful reminder</span></div></div>
      </section>
      <section id="approach" class="principles"><p>BUILT FOR STEADY MOMENTUM</p><div><h2>Less noise.<br />More <em>signal.</em></h2><span>Private by default, effortlessly fast, and made to leave you with a little more room to think.</span></div></section>
    {:else if path === "/login"}
      <Auth title="Welcome back." action="/login" submit={submit} link="/forgot" linkText="Forgot your password?" />
    {:else if path === "/register"}
      <Auth title="A better day starts here." action="/register" submit={submit} register />
    {:else if path === "/forgot"}
      <Auth title="Let's get you back in." action="/forgot" submit={submit} />
    {:else if path === "/todos" && user}
      <section class="workspace"><div class="section-heading"><div><p class="eyebrow"><span></span> FOCUS LIST</p><h1>Today, gently.</h1></div><p class="date">{new Intl.DateTimeFormat("en", { weekday: "long", month: "long", day: "numeric" }).format(new Date())}</p></div><form class="composer compact" on:submit|preventDefault={addTodo}><input bind:value={title} placeholder="Add something worth doing" /><button aria-label="Add todo">+</button></form><div class="task-list">{#each todos as todo}<article class:done={todo.done}><button class="check" on:click={() => form(`/todos/${todo.id}/toggle`).then(load)} aria-label="Toggle todo">{#if todo.done}✓{/if}</button><span>{todo.title}</span><button class="delete" on:click={() => form(`/todos/${todo.id}/delete`).then(load)} aria-label="Delete todo">×</button></article>{:else}<div class="empty">Your list is open. Add one thoughtful next step.</div>{/each}</div></section>
    {:else if path === "/notes" && user}
      <section class="workspace"><div class="section-heading"><div><p class="eyebrow"><span></span> FIELD NOTES</p><h1>Keep what matters.</h1></div><p class="date">{notes.length} notes</p></div><form class="composer" on:submit|preventDefault={addNote}><input bind:value={title} placeholder="Give this thought a title" /><textarea bind:value={body} placeholder="Write without interruption..."></textarea><button>Save note <span>→</span></button></form><div class="notes-grid">{#each notes as note}<article><small>NOTE</small><h2>{note.title}</h2><p>{note.body || "A quiet thought, waiting for its words."}</p><button class="delete" on:click={() => form(`/notes/${note.id}/delete`).then(load)}>Remove</button></article>{:else}<div class="empty">A good idea deserves a place to land.</div>{/each}</div></section>
    {:else}
      <section class="auth"><p class="eyebrow"><span></span> PRIVATE SPACE</p><h1>Your space<br />is waiting.</h1><p>Sign in to continue where you left off.</p><button on:click={() => go("/login")}>Sign in <span>→</span></button></section>
    {/if}
  </main>
  <footer><span>RUSTINY / A SMALLER, BETTER SPACE</span><span>MADE WITH RUST + SVELTE</span></footer>
</div>
