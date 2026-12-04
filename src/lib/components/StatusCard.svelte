<!-- Says in one line what is happening now, with the actions that fit: start, answer
     a reminder, pause/resume, stop. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/api.ts";
  import { mmss, postureLabel, reminderKind, reminderTitle } from "#lib/format.ts";
  import type { Posture, Response, Settings, Status } from "#lib/types.ts";

  /** Current settings, owned by the page so a save shows here straight away. */
  let { settings }: { settings: Settings | null } = $props();

  let status = $state<Status | null>(null);
  let error = $state<string | null>(null);

  const postureEnabled = $derived(settings?.posture.enabled ?? true);
  const counting = $derived(
    status !== null && ["running", "paused", "away"].includes(status.state),
  );
  // A reminder the user can answer: open or snoozed, and not hidden by pause.
  const pending = $derived(
    status !== null && (status.state === "running" || status.state === "away")
      ? status.pending
      : null,
  );
  const stage = $derived(pending ? status?.pending_stage : null);

  onMount(() => {
    const unlisten = api.onStatus((s) => (status = s));
    api.getStatus().then((s) => (status = s), showError);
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
    {#if status.state === "stopped"}
      <p class="lead">Not running.</p>
    {:else if postureEnabled}
      <p class="lead">Welcome back, are you sitting or standing?</p>
    {:else}
      <p class="lead">Welcome back.</p>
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
    {#if status.state === "paused"}
      <p class="lead">Paused. Timers frozen.</p>
    {:else if status.state === "away"}
      <p class="lead">You seem to be away. Reminders wait until you are back.</p>
      {#if pending && stage === "snoozed"}
        <p class="sub">
          {reminderKind(pending)} snoozed, back in
          <span class="time">{mmss(status.snooze_remaining_secs ?? 0)}</span>
        </p>
      {:else if pending}
        <p class="sub">Still open: {reminderTitle(pending)}</p>
      {/if}
    {:else if pending && stage === "snoozed"}
      <p class="lead">
        {reminderKind(pending)} snoozed, back in
        <span class="time">{mmss(status.snooze_remaining_secs ?? 0)}</span>
      </p>
    {:else if pending && stage === "overlay"}
      <p class="lead">Break screen is showing</p>
      <p class="sub">{reminderTitle(pending)}</p>
    {:else if pending}
      <p class="lead">{reminderTitle(pending)}</p>
    {:else}
      <p class="lead">{status.posture ? postureLabel(status.posture) : "Running"}</p>
    {/if}

    {#if pending}
      <div class="actions answer">
        <button class="primary" onclick={() => answer("done")}>Done</button>
        {#if stage !== "snoozed"}
          <button onclick={() => answer("snooze")}>Snooze</button>
        {/if}
        <button onclick={() => answer("skip")}>Skip</button>
      </div>
    {:else}
      <dl>
        {#if status.posture && status.state !== "running"}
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
    font-weight: 600;
  }
  .sub {
    margin: -0.5rem 0 1rem;
  }
  .muted {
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
  .answer {
    margin-bottom: 1rem;
    padding-bottom: 1rem;
    border-bottom: 1px solid var(--border);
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
