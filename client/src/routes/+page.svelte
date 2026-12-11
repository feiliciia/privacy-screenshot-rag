<script lang="ts">
  import { onMount } from 'svelte';

  let status = $state('Checking Rust backend...');
  let connected = $state(false);

  onMount(async () => {
    try {
      const res = await fetch('http://127.0.0.1:8080/api/health');
      const data: { status: string } = await res.json();

      connected = data.status === 'ok';
      status = connected ? 'Connected (status: ok)' : 'Unexpected response';
    } catch {
      connected = false;
      status = `Offline (Rust server not running)`;
    }
  });
</script>

<main>
  <h1>Privacy Screenshot RAG</h1>
  <p>
    <strong>Backend Status:</strong>
    <span style="color: {connected ? '#00ff00' : '#ff0000'}; font-weight: 600;">
      {status}
    </span>
  </p>
</main>