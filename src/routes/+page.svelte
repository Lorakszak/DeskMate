<!-- Main window: three views, Status (what is happening now), Settings and About. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/api.ts";
  import StatusCard from "#lib/components/StatusCard.svelte";
  import SettingsForm from "#lib/components/SettingsForm.svelte";
  import About from "#lib/components/About.svelte";
  import type { Settings } from "#lib/types.ts";

  type Tab = "status" | "settings" | "about";
  const tabs: { id: Tab; label: string }[] = [
    { id: "status", label: "Status" },
    { id: "settings", label: "Settings" },
    { id: "about", label: "About" },
  ];

  let tab = $state<Tab>("status");
  // Settings in effect; updated on save so the status view follows immediately.
  let settings = $state<Settings | null>(null);

  onMount(() => {
    api.getSettings().then(
      (s) => (settings = s),
      (e) => console.error("deskmate: cannot load settings", e),
    );
  });
</script>

<main>
  <h1>DeskMate</h1>
  <nav class="tabs">
    {#each tabs as t (t.id)}
      <button
        class:active={tab === t.id}
        aria-current={tab === t.id ? "page" : undefined}
        onclick={() => (tab = t.id)}
      >
        {t.label}
      </button>
    {/each}
  </nav>
  <!-- Views stay mounted so unsaved edits survive switching tabs. -->
  <div hidden={tab !== "status"}>
    <StatusCard {settings} />
  </div>
  <div hidden={tab !== "settings"}>
    <SettingsForm onsaved={(s) => (settings = s)} />
  </div>
  <div hidden={tab !== "about"}>
    <About />
  </div>
</main>

<style>
  :global(:root) {
    --bg: #f6f7f9;
    --surface: #ffffff;
    --text: #1d2330;
    --muted: #5d6677;
    --border: #dde1e8;
    --accent: #2f6fdf;
    --accent-text: #ffffff;
    --error: #b3261e;
    --ok: #1e7b34;
    color-scheme: light dark;
  }
  @media (prefers-color-scheme: dark) {
    :global(:root) {
      --bg: #16191f;
      --surface: #1f232b;
      --text: #e6e9ef;
      --muted: #9aa3b2;
      --border: #333946;
      --accent: #5b8ff0;
      --accent-text: #0d1117;
      --error: #f2867e;
      --ok: #6fcf8a;
    }
  }
  :global(body) {
    margin: 0;
    background: var(--bg);
    color: var(--text);
    font-family: system-ui, sans-serif;
    font-size: 15px;
  }
  :global(button) {
    font: inherit;
    padding: 0.5rem 0.9rem;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    cursor: pointer;
  }
  :global(button.primary) {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  :global(button:disabled) {
    opacity: 0.5;
    cursor: default;
  }
  main {
    max-width: 32rem;
    margin: 0 auto;
    padding: 1.5rem 1rem;
  }
  h1 {
    font-size: 1.4rem;
    margin: 0 0 1rem;
  }
  .tabs {
    display: flex;
    gap: 0.25rem;
    margin-bottom: 1rem;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    background: none;
    color: var(--muted);
  }
  .tabs button.active {
    border-bottom-color: var(--accent);
    color: var(--text);
    font-weight: 600;
  }
</style>
