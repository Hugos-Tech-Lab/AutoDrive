<script lang="ts">
  let { label }: { label: string } = $props();
</script>

<div class="wrap">
  <div class="panel">
    <span class="label">{label}</span>
    <span class="soon">Coming soon</span>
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
    border: 1px solid #1f2636;
    background: #0e1119cc;
  }

  .label {
    font-size: 1.5rem;
    color: #d8e1f0;
  }

  .soon {
    color: #ff3c3c;
    text-transform: uppercase;
  }
</style>
