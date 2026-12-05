<!-- About DeskMate: what it is, version, license, not-medical-advice note, project link. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/api.ts";

  let version = $state<string | null>(null);
  let linkError = $state<string | null>(null);

  onMount(() => {
    api.appVersion().then(
      (v) => (version = v),
      (e) => console.error("deskmate: cannot read version", e),
    );
  });

  async function openProject(event: MouseEvent) {
    // Open in the default browser, never inside the app window.
    event.preventDefault();
    linkError = null;
    try {
      await api.openProjectPage();
    } catch (e) {
      linkError = `Could not open the link: ${String(e)}`;
    }
  }
</script>

<section class="card">
  <h2>DeskMate</h2>
  <p>Reminders to switch between sitting and standing and to rest your eyes.</p>
  <dl>
    <dt>Version</dt>
    <dd>{version ?? "..."}</dd>
    <dt>License</dt>
    <dd>GPL-3.0</dd>
    <dt>Source</dt>
    <dd>
      <a href={api.PROJECT_URL} onclick={openProject}>{api.PROJECT_URL}</a>
    </dd>
  </dl>
  {#if linkError}
    <p class="error">{linkError}</p>
  {/if}
  <p class="note">
    Not medical advice. DeskMate gives general reminders, not health or medical guidance.
  </p>
</section>

<style>
  .card {
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 1.25rem;
    background: var(--surface);
  }
  h2 {
    font-size: 1.15rem;
    margin: 0 0 0.5rem;
  }
  p {
    margin: 0.5rem 0;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 0.4rem 1rem;
    margin: 1rem 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    word-break: break-all;
  }
  a {
    color: var(--accent);
  }
  .note {
    color: var(--muted);
    font-size: 0.9rem;
    border-top: 1px solid var(--border);
    padding-top: 0.75rem;
  }
  .error {
    color: var(--error);
  }
</style>
