<script lang="ts">
</script>

<svelte:head>
  <title>Vehicles · AutoDrive</title>
</svelte:head>

<div class="wrap">
  <div class="panel">
    <span class="label">VEHICLES</span>
    <span class="hint">Pick a car from the menu</span>
  </div>
</div>

<style>
  .wrap {
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.75rem;
    padding: 2.5rem 4rem;
    border: 1px solid var(--line);
    background: #0e1119cc;
  }

  .label {
    font-size: 1.5rem;
    color: var(--text);
  }

  .hint {
    color: var(--dim);
  }
</style>
