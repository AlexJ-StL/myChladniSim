<script>
  import { onMount } from 'svelte';
  import { devicePixelRatio } from 'svelte/reactivity/window';
  import Hud from './Hud.svelte';
  import Pins from './Pins.svelte';
  import LocalTrack from './LocalTrack.svelte';
  import Visualization from './Visualization.svelte';
  import TimeControls from './TimeControls.svelte';
  import SourceControls from './SourceControls.svelte';
  import { sim, addSource, showToast } from './simulation.svelte.js';
  import { loadedFromHash } from './sharing.js';
  import { Renderer } from './renderer.js';

  let glCanvas, fallbackCanvas, tempo;
  let renderer = $state.raw();
  let width = $state(0);
  let height = $state(0);
  let player = $state();
  let sidebarOpen = $state(true);
  let useWebGL = $state(true);
  let fps = $state(0);
  const synced = $derived(player?.isSynced() ?? false);
  const playing = $derived(synced ? player.isPlaying() : sim.playing);

  $effect(() => {
    renderer?.resize(width, height, devicePixelRatio.current);
  });

  $effect(() => {
    if (!renderer) return;
    const sources = sim.sources.flatMap(s => [s.x, s.y, s.freq, s.amp, s.phase]);
    renderer.configure(new Float32Array(sources), sim.mode, sim.palette);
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
    if (sim.surface) return renderer.resetCamera();
    const rect = event.currentTarget.getBoundingClientRect();
    addSource((event.clientX - rect.left) / rect.width, (event.clientY - rect.top) / rect.height);
  }

  function startOrbit(event) {
    if (sim.surface && event.button === 0) event.currentTarget.setPointerCapture(event.pointerId);
  }

  function orbit(event) {
    if (sim.surface && event.currentTarget.hasPointerCapture(event.pointerId)) {
      renderer.orbit(event.movementX, event.movementY);
    }
  }

  function zoom(event) {
    if (sim.surface) renderer.zoom(event.deltaY * (event.deltaMode === 1 ? 16 : 1));
  }

  onMount(() => {
    renderer = new Renderer(glCanvas, fallbackCanvas);
    useWebGL = renderer.useWebGL;
    if (!useWebGL && sim.surface) {
      sim.surface = false;
      showToast('3D needs WebGL. Showing the 2D pattern.');
    } else if (loadedFromHash) {
      showToast('Shared pattern loaded!');
    }

    let lastTime = performance.now();
    let fpsStart = lastTime;
    let frames = 0;
    let frameId;

    function render(now) {
      const dt = Math.min((now - lastTime) / 1000, 0.1);
      lastTime = now;
      const delta = synced ? player.advance() : tempo.advance(dt);
      renderer.render(delta, sim.sharpness, sim.surface);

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
      renderer.free();
    };
  });
</script>

<svelte:window onkeydown={handleKey} />

<main id="viewportContainer" bind:clientWidth={width} bind:clientHeight={height} class="relative flex-1 h-full w-full overflow-hidden bg-black no-select">
  <canvas
    id="glCanvas" bind:this={glCanvas}
    ondblclick={placeSource} onpointerdown={startOrbit} onpointermove={orbit} onwheel={zoom}
    class={['w-full h-full', sim.surface ? 'cursor-grab active:cursor-grabbing' : 'cursor-crosshair', { hidden: !useWebGL }]}
  ></canvas>
  <canvas id="fallbackCanvas" bind:this={fallbackCanvas} ondblclick={placeSource} class={['w-full h-full cursor-crosshair', { hidden: useWebGL }]}></canvas>
  {#if !sim.surface}<Pins />{/if}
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
