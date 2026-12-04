<!-- Shows current posture, time until the next reminder, and pause/resume. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import { mmss, postureLabel, reminderTitle } from "$lib/format";
  import type { Posture, Response, Settings, Status } from "$lib/types";

  let status = $state<Status | null>(null);
  let settings = $state<Settings | null>(null);
  let error = $state<string | null>(null);

  const postureEnabled = $derived(settings?.posture.enabled ?? true);
  const counting = $derived(
    status !== null && ["running", "paused", "away"].includes(status.state),
  );

  onMount(() => {
    const unlisten = api.onStatus((s) => (status = s));
    api.getStatus().then((s) => (status = s), showError);
    api.getSettings().then((s) => (settings = s), showError);
    return () => {
      unlisten.then((f) => f());
    };
  });

  function showError(e: unknown) {
    error = String(e);
  }

  async function run(call: () => Promise<void>) {
    error = null;
    try {
      await call();
    } catch (e) {
      showError(e);
    }
  }

  const start = (posture: Posture | null) => run(() => api.start(posture));
  const answer = (response: Response) => run(() => api.respond(response));
</script>

<section class="card">
  {#if status === null}
    <p class="muted">Loading...</p>
  {:else if status.state === "stopped" || status.state === "awaiting_posture"}
    {#if status.state === "awaiting_posture"}
      <p class="lead">Welcome back, are you sitting or standing?</p>
    {:else}
      <p class="lead">Not running.</p>
    {/if}
    <div class="actions">
      {#if postureEnabled}
        <button class="primary" onclick={() => start("sitting")}>Start sitting</button>
        <button class="primary" onclick={() => start("standing")}>Start standing</button>
      {:else}
        <button class="primary" onclick={() => start(null)}>Start</button>
      {/if}
    </div>
  {:else if counting}
    <dl>
      {#if status.posture}
        <dt>Now</dt>
        <dd>{postureLabel(status.posture)}</dd>
      {/if}
      {#if status.next_posture_change_secs !== null}
        <dt>{status.posture === "sitting" ? "Stand up in" : "Sit down in"}</dt>
        <dd class="time">{mmss(status.next_posture_change_secs)}</dd>
      {/if}
      {#if status.next_eye_break_secs !== null}
        <dt>Eye break in</dt>
        <dd class="time">{mmss(status.next_eye_break_secs)}</dd>
      {/if}
    </dl>

    {#if status.state === "paused"}
      <p class="note">Paused.</p>
    {:else if status.state === "away"}
      <p class="note">Away. Reminders wait until you are back.</p>
    {/if}

    {#if status.pending}
      <div class="pending">
        <p>{reminderTitle(status.pending)}</p>
        <div class="actions">
          <button class="primary" onclick={() => answer("done")}>Done</button>
          <button onclick={() => answer("snooze")}>Snooze</button>
          <button onclick={() => answer("skip")}>Skip</button>
        </div>
      </div>
    {/if}

    <div class="actions">
      {#if status.state === "paused"}
        <button onclick={() => run(api.resume)}>Resume</button>
      {:else}
        <button onclick={() => run(api.pause)} disabled={status.state !== "running"}>
          Pause
        </button>
      {/if}
      <button onclick={() => run(api.stop)}>Stop</button>
    </div>
  {/if}

  {#if error}
    <p class="error">{error}</p>
  {/if}
</section>

<style>
  .card {
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 1.25rem;
    background: var(--surface);
  }
  .lead {
    margin: 0 0 1rem;
    font-size: 1.05rem;
  }
  .muted,
  .note {
    color: var(--muted);
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.5rem 1rem;
    margin: 0 0 1rem;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    text-align: right;
    font-weight: 600;
  }
  .time {
    font-variant-numeric: tabular-nums;
  }
  .pending {
    border-top: 1px solid var(--border);
    margin: 1rem 0;
    padding-top: 1rem;
  }
  .pending p {
    margin: 0 0 0.75rem;
    font-weight: 600;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .error {
    color: var(--error);
    margin: 1rem 0 0;
  }
</style>
