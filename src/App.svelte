<script>
  import { onMount } from 'svelte';
  import Hud from './Hud.svelte';
  import Pins from './Pins.svelte';
  import LocalTrack from './LocalTrack.svelte';
  import Visualization from './Visualization.svelte';
  import TimeControls from './TimeControls.svelte';
  import SourceControls from './SourceControls.svelte';
  import { sim, addSource, showToast } from './simulation.svelte.js';
  import { loadedFromHash } from './sharing.js';
  import { createRenderer } from './renderer.js';

  let glCanvas, fallbackCanvas, tempo;
  let player = $state();
  let sidebarOpen = $state(true);
  let useWebGL = $state(true);
  let fps = $state(0);
  const synced = $derived(player?.isSynced() ?? false);
  const playing = $derived(synced ? player.isPlaying() : sim.playing);

  // Keep reactive proxies out of the fallback renderer's inner pixel loop.
  const config = $derived({
    sources: $state.snapshot(sim.sources),
    mode: sim.mode,
    palette: sim.palette
  });

  function togglePlay() {
    if (synced) player.togglePlay();
    else sim.playing = !sim.playing;
  }

  function handleKey(event) {
    if (event.code !== 'Space' || event.target.closest('input, select, textarea, button, audio')) return;
    event.preventDefault();
    togglePlay();
  }

  function placeSource(event) {
    const rect = event.currentTarget.getBoundingClientRect();
    addSource((event.clientX - rect.left) / rect.width, (event.clientY - rect.top) / rect.height);
  }

  onMount(() => {
    const renderer = createRenderer(glCanvas, fallbackCanvas);
    useWebGL = renderer.useWebGL;
    if (loadedFromHash) showToast('Shared pattern loaded!');

    let time = 0;
    let lastTime = performance.now();
    let fpsStart = lastTime;
    let frames = 0;
    let frameId;

    function render(now) {
      const dt = Math.min((now - lastTime) / 1000, 0.1);
      lastTime = now;
      time += synced ? player.advance() : tempo.advance(dt);
      renderer.render(config, time, sim.sharpness);

      frames++;
      if (now - fpsStart >= 500) {
        fps = Math.round(frames * 1000 / (now - fpsStart));
        frames = 0;
        fpsStart = now;
      }
      frameId = requestAnimationFrame(render);
    }

    frameId = requestAnimationFrame(render);
    return () => {
      cancelAnimationFrame(frameId);
      renderer.destroy();
    };
  });
</script>

<svelte:window onkeydown={handleKey} />

<main id="viewportContainer" class="relative flex-1 h-full w-full overflow-hidden bg-black no-select">
  <canvas id="glCanvas" bind:this={glCanvas} ondblclick={placeSource} class={['w-full h-full cursor-crosshair', { hidden: !useWebGL }]}></canvas>
  <canvas id="fallbackCanvas" bind:this={fallbackCanvas} ondblclick={placeSource} class={['w-full h-full cursor-crosshair', { hidden: useWebGL }]}></canvas>
  <Pins />
  <Hud {useWebGL} {synced} {playing} {togglePlay} {sidebarOpen} openSidebar={() => sidebarOpen = true} />
</main>

<aside id="sidebar" class={['relative z-40 h-full w-80 sm:w-[340px] flex-shrink-0 bg-surface-800 border-l border-slate-700/60 flex flex-col shadow-2xl transition-all duration-300 ease-in-out', { hidden: !sidebarOpen }]}>
  <!-- Sidebar Header -->
  <div class="flex items-center justify-between px-4 py-3.5 border-b border-slate-700/60 bg-surface-800/95">
    <div class="flex items-center gap-2">
      <div class="w-7 h-7 rounded-lg bg-gradient-to-br from-sky-500 to-indigo-600 flex items-center justify-center shadow-lg shadow-sky-500/20">
        <svg class="w-4 h-4 text-white" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="7" stroke-dasharray="3 3"/><circle cx="12" cy="12" r="10" stroke-opacity="0.4"/></svg>
      </div>
      <div>
        <h2 class="text-sm font-semibold text-slate-100 leading-tight">Wave Controls</h2>
        <p class="text-[10px] text-slate-400">Real-time 2D superposition</p>
      </div>
    </div>
    <button id="closeSidebarBtn" onclick={() => sidebarOpen = false} title="Collapse Panel" aria-label="Collapse controls panel" class="p-1.5 rounded-lg text-slate-400 hover:text-slate-100 hover:bg-slate-700/60 transition">
      <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M13 5l7 7-7 7M5 5l7 7-7 7"/></svg>
    </button>
  </div>

  <!-- Scrollable Controls Body -->
  <div class="flex-1 overflow-y-auto px-4 py-4 space-y-5">
    <LocalTrack bind:this={player} />
    <Visualization />
    <TimeControls bind:this={tempo} {synced} {togglePlay} />
    <SourceControls />
  </div>

  <!-- Footer Info -->
  <div class="px-4 py-2.5 border-t border-slate-700/60 bg-surface-900/40 flex items-center justify-between text-[10px] text-slate-500 font-mono">
    <span>GLSL Superposition Engine</span>
    <span id="fpsCounter">{fps} FPS</span>
  </div>
</aside>
