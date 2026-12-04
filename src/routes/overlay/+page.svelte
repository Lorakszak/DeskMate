<!-- Fullscreen break screen shown on every monitor: break message, eye instruction, a
     rotating tip, countdown, then Done. Plays the optional sound once, from overlay-0 only. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/api.ts";
  import { EYE_TIP, mmss, reminderTitle } from "#lib/format.ts";
  import { pickTip } from "#lib/tips.ts";
  import type { Response, Settings, Status } from "#lib/types.ts";

  // Fixed for this window's life, so status updates do not change the tip. The shell
  // sets the seed, the same for every overlay window opened together.
  const tipSeed =
    (window as { __DESKMATE_TIP_SEED__?: number }).__DESKMATE_TIP_SEED__ ??
    Math.floor(Math.random() * 1e9);

  let status = $state<Status | null>(null);
  let breakSeconds = $state(20);
  let settingsLoaded = $state(false);
  let now = $state(Date.now());
  // When the eye break countdown ends; set the first time an eye-only reminder shows.
  let deadline = $state<number | null>(null);

  const reminder = $derived(status?.pending ?? null);
  const tip = $derived(reminder ? pickTip(reminder, tipSeed) : null);
  const eyeOnly = $derived(reminder !== null && reminder.eye_break && reminder.change_to === null);
  const remaining = $derived(
    deadline === null ? breakSeconds : Math.max(0, Math.ceil((deadline - now) / 1000)),
  );

  $effect(() => {
    if (eyeOnly && settingsLoaded && deadline === null) deadline = Date.now() + breakSeconds * 1000;
  });

  onMount(() => {
    const unlisten = api.onStatus((s) => (status = s));
    api.getStatus().then((s) => (status = s));
    api.getSettings().then((s) => {
      breakSeconds = s.eyes.break_seconds;
      settingsLoaded = true;
      playSound(s);
    });
    const timer = setInterval(() => (now = Date.now()), 250);
    return () => {
      clearInterval(timer);
      unlisten.then((f) => f());
    };
  });

  // With the "overlay" style no notification comes first, so the break screen plays the
  // sound (other styles already played it with the notification). Runs once, when the
  // window opens; only overlay-0 plays it, so it is heard once, not once per monitor.
  function playSound(s: Settings) {
    if (!s.reminders.sound || s.reminders.style !== "overlay") return;
    if (api.windowLabel() !== "overlay-0") return;
    new Audio("/sounds/chime.wav").play().catch((e) => {
      console.error("deskmate: cannot play reminder sound", e);
    });
  }

  // An eye-only break offers only Skip during the countdown; Done appears when it ends.
  const answer = (response: Response) => api.respond(response).catch(() => {});
</script>

<main>
  {#if reminder}
    <h1>{reminderTitle(reminder)}</h1>
    {#if reminder.eye_break}
      <p class="tip">{EYE_TIP}</p>
    {/if}
    {#if tip}
      <p class="extra-tip">{tip}</p>
    {/if}
    {#if eyeOnly && remaining > 0}
      <p class="countdown" aria-live="polite">{mmss(remaining)}</p>
      <progress max={breakSeconds} value={breakSeconds - remaining}></progress>
      <div class="actions">
        <button onclick={() => answer("skip")}>Skip</button>
      </div>
    {:else if eyeOnly}
      <p class="countdown" aria-live="polite">Break done</p>
      <div class="actions">
        <button class="primary" onclick={() => answer("done")}>Done</button>
      </div>
    {:else}
      <div class="actions">
        <button class="primary" onclick={() => answer("done")}>Done</button>
        <button onclick={() => answer("snooze")}>Snooze</button>
        <button onclick={() => answer("skip")}>Skip</button>
      </div>
    {/if}
  {:else}
    <h1>Break</h1>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    background: #10141b;
    color: #e9edf3;
    font-family: system-ui, sans-serif;
    overflow: hidden;
  }
  main {
    box-sizing: border-box;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1.25rem;
    padding: 2rem;
    text-align: center;
  }
  h1 {
    font-size: 2.6rem;
    font-weight: 600;
    margin: 0;
  }
  .tip {
    font-size: 1.3rem;
    color: #b8c1cf;
    margin: 0;
  }
  .extra-tip {
    font-size: 1.05rem;
    color: #8f9aab;
    max-width: 40rem;
    margin: 0;
  }
  .countdown {
    font-size: 4.5rem;
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    margin: 0;
  }
  progress {
    width: min(24rem, 80vw);
    height: 0.5rem;
    accent-color: #5b8ff0;
  }
  .actions {
    display: flex;
    gap: 0.75rem;
    margin-top: 1rem;
  }
  button {
    font: inherit;
    font-size: 1.1rem;
    padding: 0.7rem 1.6rem;
    border-radius: 8px;
    border: 1px solid #3a4352;
    background: #1c222c;
    color: inherit;
    cursor: pointer;
  }
  button.primary {
    background: #5b8ff0;
    border-color: #5b8ff0;
    color: #0d1117;
  }
</style>
