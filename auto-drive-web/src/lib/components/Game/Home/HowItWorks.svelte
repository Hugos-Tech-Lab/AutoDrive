<script lang="ts">
  // Static content; no props.
</script>

<section class="how" aria-labelledby="how-title">
  <h2 id="how-title">HOW IT WORKS</h2>
  <ol>
    <li>
      <span class="num">01</span>
      <h3>WRITE</h3>
      <p>Code a driving script in the browser editor, using the AutoDrive SDK.</p>
    </li>
    <li>
      <span class="num">02</span>
      <h3>QUEUE</h3>
      <p>Your script is sent to a real car in the lab and runs on its onboard chips.</p>
    </li>
    <li>
      <span class="num">03</span>
      <h3>RACE</h3>
      <p>The clock runs until the car finishes. Fastest time takes the leaderboard.</p>
    </li>
  </ol>
</section>

<style>
  /* The global stylesheet gives every <section> full height and a border. */
  .how {
    min-height: 0;
    border-bottom: none;
  }

  h2 {
    margin: 0 0 1rem;
    color: var(--dim, #5c6780);
    font-size: 0.9rem;
  }

  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
  }

  li {
    padding: 1rem 1.25rem;
    border: 1px solid var(--line, #1f2636);
    background: var(--panel, #0e1119);
  }

  .num {
    color: var(--neon, #ff3c3c);
    font-size: 0.8rem;
  }

  h3 {
    margin: 0.25rem 0 0.5rem;
    color: var(--text, #d8e1f0);
    font-size: 1.2rem;
  }

  p {
    margin: 0;
    color: var(--dim, #5c6780);
    font-size: 0.85rem;
    line-height: 1.5;
    letter-spacing: 0.02em;
  }

  @media (max-width: 800px) {
    ol {
      grid-template-columns: 1fr;
    }
  }
</style>
