<!-- Editable settings: presets, sit/stand minutes, eye break, reminder style. Changes
     apply only on Save; the core validates them and its errors are listed here. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/api.ts";
  import type { Preset, Settings } from "#lib/types.ts";

  /** Called with the settings now in effect after a successful save. */
  let { onsaved }: { onsaved: (settings: Settings) => void } = $props();

  // `saved` is what the app runs with; `form` is what the user is editing.
  let saved = $state<Settings | null>(null);
  let form = $state<Settings | null>(null);
  let errors = $state<string[]>([]);
  let justSaved = $state(false);
  let saving = $state(false);
  let path = $state<string | null>(null);
  let savedTimer: ReturnType<typeof setTimeout> | undefined;

  const dirty = $derived(
    form !== null && saved !== null && JSON.stringify(form) !== JSON.stringify(saved),
  );

  const presets: { id: Preset; label: string }[] = [
    { id: "full", label: "Full" },
    { id: "sit_stand", label: "Sit/Stand" },
    { id: "eyes_only", label: "Eyes only" },
  ];

  // Preset values from the core, to name the settings in use.
  let presetValues = $state<Partial<Record<Preset, Settings>>>({});

  /** Same plan, ignoring the sound preference (presets never set it). */
  function samePlan(a: Settings, b: Settings): boolean {
    const strip = (s: Settings) => ({ ...s, reminders: { ...s.reminders, sound: false } });
    return JSON.stringify(strip(a)) === JSON.stringify(strip(b));
  }

  const inUse = $derived.by(() => {
    if (saved === null) return null;
    const current = saved;
    const match = presets.find((p) => {
      const value = presetValues[p.id];
      return value !== undefined && samePlan(current, value);
    });
    return match ? `${match.label} preset` : "Custom settings";
  });

  onMount(() => {
    load();
    for (const p of presets) {
      api.getPreset(p.id).then(
        (value) => (presetValues[p.id] = value),
        () => {},
      );
    }
    api.getSettingsPath().then(
      (p) => (path = p),
      () => (path = null),
    );
    return () => clearTimeout(savedTimer);
  });

  async function load() {
    errors = [];
    try {
      const current = await api.getSettings();
      saved = current;
      form = structuredClone(current);
    } catch (e) {
      errors = toErrors(e);
    }
  }

  async function applyPreset(preset: Preset) {
    errors = [];
    try {
      const next = await api.getPreset(preset);
      // A preset sets the reminder plan; keep the user's sound preference.
      if (form) next.reminders.sound = form.reminders.sound;
      form = next;
    } catch (e) {
      errors = toErrors(e);
    }
  }

  /** Empty or fractional number fields, which the backend cannot read. */
  function numberErrors(s: Settings): string[] {
    const fields: [string, unknown][] = [
      ["Sitting minutes", s.posture.sit_minutes],
      ["Standing minutes", s.posture.stand_minutes],
      ["Eye break interval minutes", s.eyes.interval_minutes],
      ["Eye break seconds", s.eyes.break_seconds],
      ["Escalate after seconds", s.reminders.escalate_after_seconds],
      ["Snooze minutes", s.reminders.snooze_minutes],
      ["Merge window seconds", s.reminders.merge_window_seconds],
      ["Away break minutes", s.away.break_after_minutes],
    ];
    return fields
      .filter(([, v]) => typeof v !== "number" || !Number.isInteger(v) || v < 0)
      .map(([name]) => `${name} must be a whole number`);
  }

  // The backend rejects with a list of validation errors, or a single string.
  function toErrors(e: unknown): string[] {
    return Array.isArray(e) ? e.map(String) : [String(e)];
  }

  async function save() {
    if (form === null) return;
    const settings = $state.snapshot(form) as Settings;
    errors = numberErrors(settings);
    if (errors.length > 0) return;
    saving = true;
    try {
      await api.saveSettings(settings);
      // Reload so the form shows exactly what the app now uses.
      await load();
      if (saved) onsaved(saved);
      justSaved = true;
      clearTimeout(savedTimer);
      savedTimer = setTimeout(() => (justSaved = false), 2500);
    } catch (e) {
      errors = toErrors(e);
    } finally {
      saving = false;
    }
  }
</script>

<section class="card">
  {#if form === null}
    <p class="muted">Loading...</p>
  {:else}
    {#if inUse}
      <p class="in-use">In use: <strong>{inUse}</strong></p>
      <p class="muted hint">
        DeskMate always runs with these settings and loads them on start. Changes below
        apply when you press Save and apply.
      </p>
    {/if}

    <div class="presets">
      <span class="muted">Start from a preset</span>
      {#each presets as p (p.id)}
        <button type="button" onclick={() => applyPreset(p.id)}>{p.label}</button>
      {/each}
    </div>
    <p class="muted hint">A preset only fills in the form. Nothing changes until you save.</p>

    <fieldset>
      <legend>Sitting and standing</legend>
      <label class="check">
        <input type="checkbox" bind:checked={form.posture.enabled} />
        Remind me to switch between sitting and standing
      </label>
      <label class="row">
        <span>Sit for</span>
        <input
          type="number"
          min="1"
          max="480"
          bind:value={form.posture.sit_minutes}
          disabled={!form.posture.enabled}
        />
        <span>minutes</span>
      </label>
      <label class="row">
        <span>Stand for</span>
        <input
          type="number"
          min="1"
          max="480"
          bind:value={form.posture.stand_minutes}
          disabled={!form.posture.enabled}
        />
        <span>minutes</span>
      </label>
    </fieldset>

    <fieldset>
      <legend>Eye breaks</legend>
      <label class="check">
        <input type="checkbox" bind:checked={form.eyes.enabled} />
        Remind me to rest my eyes
      </label>
      <label class="row">
        <span>Eye breaks</span>
        <select bind:value={form.eyes.mode} disabled={!form.eyes.enabled}>
          <option value="separate">On their own timer</option>
          <option value="with_posture_change" disabled={!form.posture.enabled}>
            With each posture change
          </option>
        </select>
      </label>
      <label class="row">
        <span>Every</span>
        <input
          type="number"
          min="1"
          max="240"
          bind:value={form.eyes.interval_minutes}
          disabled={!form.eyes.enabled || form.eyes.mode !== "separate"}
        />
        <span>minutes</span>
      </label>
      <label class="row">
        <span>Rest for</span>
        <input
          type="number"
          min="5"
          max="600"
          bind:value={form.eyes.break_seconds}
          disabled={!form.eyes.enabled}
        />
        <span>seconds</span>
      </label>
    </fieldset>

    <fieldset>
      <legend>Reminders</legend>
      <label class="row">
        <span>Style</span>
        <select bind:value={form.reminders.style}>
          <option value="notification">Notification only</option>
          <option value="escalating">Notification, then break screen</option>
          <option value="overlay">Break screen straight away</option>
        </select>
      </label>
      <label class="row">
        <span>Break screen after</span>
        <input
          type="number"
          min="10"
          max="3600"
          bind:value={form.reminders.escalate_after_seconds}
          disabled={form.reminders.style !== "escalating"}
        />
        <span>seconds without an answer</span>
      </label>
      <label class="row">
        <span>Snooze for</span>
        <input type="number" min="1" max="120" bind:value={form.reminders.snooze_minutes} />
        <span>minutes</span>
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={form.reminders.sound} />
        Play a sound with reminders
      </label>
    </fieldset>

    <fieldset>
      <legend>Away</legend>
      <label class="row">
        <span>Count as a break after</span>
        <input type="number" min="1" max="120" bind:value={form.away.break_after_minutes} />
        <span>minutes away</span>
      </label>
    </fieldset>

    <details>
      <summary>Advanced</summary>
      <label class="row">
        <span>Combine reminders due within</span>
        <input
          type="number"
          min="0"
          max="600"
          bind:value={form.reminders.merge_window_seconds}
        />
        <span>seconds</span>
      </label>
    </details>

    {#if errors.length > 0}
      <ul class="errors">
        {#each errors as e, i (i)}
          <li>{e}</li>
        {/each}
      </ul>
    {/if}

    <div class="footer">
      <button class="primary" onclick={save} disabled={!dirty || saving}>Save and apply</button>
      <button onclick={load} disabled={!dirty || saving}>Discard changes</button>
      {#if dirty}
        <span class="muted">Unsaved changes</span>
      {:else if justSaved}
        <span class="ok">Saved and applied</span>
      {/if}
    </div>
  {/if}

  {#if path}
    <p class="path">Settings file: {path}</p>
  {/if}
</section>

<style>
  .card {
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 1.25rem;
    background: var(--surface);
  }
  .muted {
    color: var(--muted);
  }
  .in-use {
    margin: 0 0 0.25rem;
  }
  .hint {
    font-size: 0.85rem;
    margin: 0 0 1rem;
  }
  .presets {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.25rem;
  }
  fieldset {
    border: none;
    border-top: 1px solid var(--border);
    margin: 0;
    padding: 0.75rem 0;
  }
  legend {
    font-weight: 600;
    padding: 0 0.5rem 0 0;
  }
  .check,
  .row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0.4rem 0;
  }
  .row {
    flex-wrap: wrap;
  }
  .row:has(:disabled) span {
    color: var(--muted);
  }
  input[type="number"] {
    width: 5rem;
  }
  input[type="number"],
  select {
    font: inherit;
    padding: 0.3rem 0.4rem;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
  }
  input:disabled,
  select:disabled {
    opacity: 0.5;
  }
  details {
    border-top: 1px solid var(--border);
    padding: 0.75rem 0;
  }
  summary {
    cursor: pointer;
    font-weight: 600;
  }
  .errors {
    color: var(--error);
    margin: 0.5rem 0;
    padding-left: 1.25rem;
  }
  .footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    border-top: 1px solid var(--border);
    padding-top: 0.75rem;
  }
  .ok {
    color: var(--ok);
  }
  .path {
    color: var(--muted);
    font-size: 0.8rem;
    margin: 1rem 0 0;
    word-break: break-all;
  }
</style>
