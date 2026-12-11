<!--<script lang="ts">-->
<!--  import { onMount } from 'svelte';-->

<!--  let status = $state('Checking Rust backend...');-->
<!--  let connected = $state(false);-->

<!--  onMount(async () => {-->
<!--    try {-->
<!--      const res = await fetch('http://127.0.0.1:8080/api/health');-->
<!--      const data: { status: string } = await res.json();-->

<!--      connected = data.status === 'ok';-->
<!--      status = connected ? 'Connected (status: ok)' : 'Unexpected response';-->
<!--    } catch {-->
<!--      connected = false;-->
<!--      status = `Offline (Rust server not running)`;-->
<!--    }-->
<!--  });-->
<!--</script>-->

<!--<main>-->
<!--  <h1>Privacy Screenshot RAG</h1>-->
<!--  <p>-->
<!--    <strong>Backend Status:</strong>-->
<!--    <span style="color: {connected ? '#00ff00' : '#ff0000'}; font-weight: 600;">-->
<!--      {status}-->
<!--    </span>-->
<!--  </p>-->
<!--</main>-->

<script lang="ts">
    import {onMount} from 'svelte';

    const API_URL = import.meta.env.VITE_API_URL;

    let status = $state('Checking...');
    let online = $state<boolean | null>(null);
    let isDark = $state(true);

    function toggleTheme() {
        isDark = !isDark;
        document.documentElement.setAttribute('data-theme', isDark ? 'night' : 'light');
    }

    async function checkHealth() {
        online = null;
        status = 'Checking...';

        try {
            const res = await fetch(`${API_URL}/api/health`);
            const data: { status: string } = await res.json();
            online = data.status === 'ok';
            status = online ? 'Connected (ok)' : 'Unexpected response';
        } catch {
            online = false;
            status = 'Offline';
        }
    }

    onMount(checkHealth);
</script>

<main class="card w-full max-w-sm bg-base-100 shadow-sm">
    <div class="card-body gap-4">
        <div class="flex items-center justify-between">
            <h1 class="card-title text-lg">Privacy Screenshot RAG</h1>
            <button onclick={toggleTheme} class="btn btn-ghost btn-xs">
                {isDark ? 'Light' : 'Dark'}
            </button>
        </div>

        <p class="text-sm">
            Backend:
            <span
                    class="font-semibold {online === true
          ? 'text-success'
          : online === false
            ? 'text-error'
            : 'text-warning'}"
            >
        {status}
      </span>
        </p>

        <div class="card-actions justify-end">
            <button onclick={checkHealth} class="btn btn-sm btn-primary">
                Refresh
            </button>
        </div>
    </div>
</main>