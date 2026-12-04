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
