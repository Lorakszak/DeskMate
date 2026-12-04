<!-- Main window: current status (posture, time to next reminder) and settings. -->
<script lang="ts">
  import StatusCard from "$lib/components/StatusCard.svelte";
  import SettingsForm from "$lib/components/SettingsForm.svelte";
</script>

<main>
  <h1>DeskMate</h1>
  <StatusCard />
  <SettingsForm />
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
</style>
