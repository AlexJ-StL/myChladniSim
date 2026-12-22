<script>
  import { onMount } from 'svelte';
  import { devicePixelRatio } from 'svelte/reactivity/window';
  import Hud from './Hud.svelte';
  import Pins from './Pins.svelte';
  import LocalTrack from './LocalTrack.svelte';
  import Effects from './Effects.svelte';
  import { packEffects } from './effects.js';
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
  let effectsOpen = $state(sim.effects.length > 0);
  let useWebGL = $state(true);
  let fps = $state(0);
  let scale = $state(1);
  let previousEffects = [];
  const synced = $derived(player?.isSynced() ?? false);
  const playing = $derived(synced ? player.isPlaying() : sim.playing);

  $effect(() => {
    if (renderer) scale = renderer.resize(width, height, devicePixelRatio.current);
  });

  $effect(() => {
    if (!renderer) return;
    const active = sim.bypassEffects ? [] : sim.effects.filter(effect => effect.enabled && effect.mix > 0);
    // A slider edit keeps the trail. Reordering even two identical effects resets it.
    const reset = active.length !== previousEffects.length ||
      active.some((effect, i) => effect !== previousEffects[i]);
    renderer.setEffects(packEffects(active, scale), reset);
    previousEffects = active;
  });

  $effect(() => {
    if (!renderer) return;
    const sources = sim.sources.flatMap(s => [s.x, s.y, s.freq, s.amp, s.phase]);
    renderer.configure(new Float32Array(sources), sim.mode, sim.palette);
  });

  function switchTab(event) {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault();
    effectsOpen = event.key === 'End' || (event.key !== 'Home' && !effectsOpen);
    event.currentTarget.querySelector(effectsOpen ? '#effectsTab' : '#wavesTab').focus();
  }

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
      const trackDelta = player.advance(dt);
      const delta = synced ? trackDelta : tempo.advance(dt);
      renderer.render(delta, sim.liveWidth ?? sim.sharpness, sim.surface, playing ? dt : 0);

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
  <div class="flex items-center gap-2 pl-3 pr-2 border-b border-slate-700/60">
    <div role="tablist" tabindex="-1" aria-label="Control panel" onkeydown={switchTab} class="flex flex-1 gap-2">
      <button id="wavesTab" role="tab" aria-selected={!effectsOpen} aria-controls="wavesPanel"
        tabindex={effectsOpen ? -1 : 0} onclick={() => effectsOpen = false}
        class="flex flex-1 items-center justify-center gap-1.5 py-4 text-xs font-semibold text-slate-400 hover:text-slate-100 border-b-2 border-transparent aria-selected:border-sky-400 aria-selected:text-sky-300">
        <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="1.8" viewBox="0 0 24 24" aria-hidden="true">
          <path stroke-linecap="round" d="M2 12h3l3-9 5 18 3-13 3 4h3"/>
        </svg>
        Wave Controls
      </button>
      <button id="effectsTab" role="tab" aria-selected={effectsOpen} aria-controls="effectsPanel"
        tabindex={effectsOpen ? 0 : -1} onclick={() => effectsOpen = true}
        class="flex flex-1 items-center justify-center gap-1.5 py-4 text-xs font-semibold text-slate-400 hover:text-slate-100 border-b-2 border-transparent aria-selected:border-sky-400 aria-selected:text-sky-300">
        <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.8" viewBox="0 0 24 24" aria-hidden="true">
          <path d="m12 3 10 5-10 5L2 8Z M2 12l10 5 10-5 M2 16l10 5 10-5"/>
        </svg>
        Effects
        {#if sim.effects.length}
          <span class="rounded bg-slate-700/60 px-1.5 text-[10px] font-mono">{sim.effects.length}</span>
        {/if}
      </button>
    </div>
    <button id="closeSidebarBtn" onclick={() => sidebarOpen = false} title="Collapse Panel" aria-label="Collapse controls panel" class="p-1.5 rounded-lg text-slate-400 hover:text-slate-100 hover:bg-slate-700/60 transition">
      <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M13 5l7 7-7 7M5 5l7 7-7 7"/></svg>
    </button>
  </div>

  <!-- Keep playback and the animation clock mounted while editing effects. -->
  <div id="wavesPanel" role="tabpanel" aria-labelledby="wavesTab"
    class={['flex-1 overflow-y-auto px-4 py-4 space-y-5', { hidden: effectsOpen }]}>
    <LocalTrack bind:this={player} />
    <Visualization />
    <TimeControls bind:this={tempo} {synced} {togglePlay} />
    <SourceControls />
  </div>

  <div id="effectsPanel" role="tabpanel" aria-labelledby="effectsTab"
    class={['flex-1 min-h-0 flex flex-col overflow-y-auto', { hidden: !effectsOpen }]}>
    <Effects />
  </div>

  <!-- Footer Info -->
  <div class="px-4 py-2.5 border-t border-slate-700/60 bg-surface-900/40 flex items-center justify-between text-[10px] text-slate-500 font-mono">
    <span>GLSL Superposition Engine</span>
    <span id="fpsCounter">{fps} FPS</span>
  </div>
</aside>
