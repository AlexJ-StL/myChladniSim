<script>
  import { sim, MAX_SOURCES, addSource } from './simulation.svelte.js';
  import { copyShareLink, getSafeUrl } from './sharing.js';

  let { useWebGL, synced, playing, togglePlay, sidebarOpen, openSidebar } = $props();
  const active = $derived(sim.sources[sim.selectedIndex]);
  const trackName = $derived(sim.trackName.trim());
  const trackUrl = $derived(getSafeUrl(sim.trackUrl));
</script>

<!-- Top-Left Minimal HUD Readout -->
<div class="absolute top-3 left-3 sm:top-4 sm:left-4 z-20 flex flex-wrap items-center gap-2 pointer-events-none">
  <div class="pointer-events-auto flex items-center gap-2.5 bg-surface-800/80 backdrop-blur-md border border-slate-700/60 rounded-xl px-3.5 py-2 shadow-xl">
    <div class="flex items-center gap-2">
      <span class="relative flex h-2.5 w-2.5">
        <span id="statusPing" class={['animate-ping absolute inline-flex h-full w-full rounded-full bg-sky-400 opacity-75', { hidden: !playing }]}></span>
        <span id="statusDot" class="relative inline-flex rounded-full h-2.5 w-2.5 {playing ? 'bg-sky-500' : 'bg-amber-500'}"></span>
      </span>
      <h1 class="text-xs sm:text-sm font-semibold tracking-wide text-slate-100">Chladni Lab</h1>
    </div>
    <div class="h-3.5 w-px bg-slate-700"></div>
    <span id="rendererBadge" class="text-[10px] sm:text-[11px] font-mono font-medium uppercase tracking-wider text-sky-400 bg-sky-500/10 border border-sky-500/20 px-1.5 py-0.5 rounded-md">{useWebGL ? 'WebGL' : 'Canvas 2D'}</span>
    <span id="hudSourceCount" class="text-[11px] font-mono text-slate-300">{sim.sources.length}/{MAX_SOURCES} Sources</span>
  </div>

  <!-- Coordinate Readout Pill -->
  <div id="hudCoords" class="hidden md:flex items-center gap-2 bg-surface-800/75 backdrop-blur-md border border-slate-700/50 rounded-xl px-3 py-2 text-[11px] font-mono text-slate-300 shadow-lg">
    <span class="text-slate-500">ACTIVE:</span>
    <span id="hudActiveText" class="text-sky-300">S{sim.selectedIndex + 1} ({active.x.toFixed(2)}, {active.y.toFixed(2)}) · k={active.freq.toFixed(1)}</span>
  </div>

  <!-- Share Pattern Button -->
  <button id="sharePatternBtn" onclick={copyShareLink} title="Encode current pattern into URL and copy link" class="pointer-events-auto flex items-center gap-1.5 bg-sky-500/20 hover:bg-sky-500/30 backdrop-blur-md border border-sky-400/40 rounded-xl px-3 py-2 text-xs font-medium text-sky-200 shadow-xl transition active:scale-95">
    <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M8.684 13.342C8.886 12.938 9 12.482 9 12c0-.482-.114-.938-.316-1.342m0 2.684a3 3 0 110-2.684m0 2.684l6.632 3.316m-6.632-6l6.632-3.316m0 0a3 3 0 105.367-2.684 3 3 0 00-5.367 2.684zm0 9.316a3 3 0 105.368 2.684 3 3 0 00-5.368-2.684z"/></svg>
    <span class="hidden sm:inline">Share Pattern</span>
  </button>

  <!-- Paired Track Pill (Visible when a song/artist or music URL is set) -->
  <div id="hudTrackPill" class={['flex pointer-events-auto items-center gap-2 bg-surface-800/85 backdrop-blur-md border border-emerald-500/40 rounded-xl px-3 py-1.5 text-xs shadow-xl', { hidden: !trackName && !trackUrl }]}>
    <span class="text-emerald-400">♪</span>
    <span id="hudTrackLabel" class="font-medium text-slate-100 max-w-[160px] sm:max-w-[220px] truncate">{trackName || 'Listen to paired track'}</span>
    <a id="hudTrackLink" href={trackUrl || undefined} target="_blank" rel="noopener noreferrer" class={['inline-flex items-center gap-1 px-2 py-0.5 rounded-md bg-emerald-500/20 hover:bg-emerald-500/35 text-emerald-300 border border-emerald-500/30 text-[10px] font-medium transition', { hidden: !trackUrl }]}>
      Listen ↗
    </a>
  </div>
</div>

<!-- Bottom-Left Quick Action Bar (Play/Pause, Add, Pins) -->
<div class="absolute bottom-3 left-3 sm:bottom-4 sm:left-4 z-20 flex items-center gap-2 bg-surface-800/80 backdrop-blur-md border border-slate-700/60 rounded-xl p-1.5 shadow-xl">
  <button id="quickPlayBtn" onclick={togglePlay} title="Play / Pause (Space)" aria-label={synced ? 'Play or pause track and animation' : 'Play or pause animation'} class="flex items-center justify-center w-9 h-9 rounded-lg bg-sky-500/20 hover:bg-sky-500/30 text-sky-300 border border-sky-500/30 transition active:scale-95">
    <svg id="quickPauseIcon" class={['w-4 h-4', { hidden: !playing }]} fill="currentColor" viewBox="0 0 24 24"><path d="M6 5h4v14H6V5zm8 0h4v14h-4V5z"/></svg>
    <svg id="quickPlayIcon" class={['w-4 h-4', { hidden: playing }]} fill="currentColor" viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>
  </button>
  <button id="quickAddBtn" onclick={() => addSource()} title="Add Source at Center (or Double-Click Canvas)" aria-label="Add a wave source" class="flex items-center gap-1.5 px-3 h-9 rounded-lg bg-slate-700/50 hover:bg-slate-700 text-slate-200 text-xs font-medium border border-slate-600/50 transition active:scale-95">
    <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" stroke-width="2.5" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M12 4v16m8-8H4"/></svg>
    <span class="hidden sm:inline">Add Point</span>
  </button>
  {#if !sim.surface}
    <button id="quickPinsBtn" onclick={() => sim.showPins = !sim.showPins} title="Toggle Source Pins Visibility" aria-label="Toggle source pins visibility" class="flex items-center gap-1.5 px-3 h-9 rounded-lg bg-slate-700/50 hover:bg-slate-700 text-slate-200 text-xs font-medium border border-slate-600/50 transition active:scale-95">
      <svg id="pinsEyeOpen" class={['w-3.5 h-3.5 text-sky-400', { hidden: !sim.showPins }]} fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"/><path stroke-linecap="round" stroke-linejoin="round" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"/></svg>
      <svg id="pinsEyeClosed" class={['w-3.5 h-3.5 text-slate-400', { hidden: sim.showPins }]} fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l3.59 3.59m0 0A9.953 9.953 0 0112 5c4.478 0 8.268 2.943 9.543 7a10.025 10.025 0 01-4.132 5.411m0 0L21 21"/></svg>
      <span class="hidden sm:inline">Pins</span>
    </button>
  {/if}
  {#if useWebGL}
    <button
      id="surfaceToggle" title="Toggle 3D surface" aria-label="3D surface" aria-pressed={sim.surface}
      onclick={() => sim.surface = !sim.surface}
      class="flex items-center gap-1.5 px-3 h-9 rounded-lg text-xs font-medium border transition active:scale-95 {sim.surface
        ? 'bg-sky-500/20 hover:bg-sky-500/30 text-sky-300 border-sky-500/50'
        : 'bg-slate-700/50 hover:bg-slate-700 text-slate-200 border-slate-600/50'}"
    >
      <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 2 3 7v10l9 5 9-5V7zM3 7l9 5 9-5M12 12v10" />
      </svg>
      3D
    </button>
  {/if}
</div>

<!-- Subtle Interaction Hint -->
<div class="hidden lg:block absolute bottom-4 right-4 z-10 pointer-events-none">
  <div class="bg-surface-900/60 backdrop-blur-sm border border-slate-800/70 rounded-lg px-2.5 py-1 text-[11px] text-slate-400">
    {#if sim.surface}
      Drag to orbit · Scroll to zoom · Double-click to reset
    {:else}
      Drag pins to move · Double-click canvas to place source · Space to play/pause
    {/if}
  </div>
</div>

<!-- Floating Toggle Button when Sidebar is Collapsed -->
<button id="openSidebarBtn" onclick={openSidebar} aria-label="Open controls panel" class={['absolute top-3 right-3 sm:top-4 sm:right-4 z-30 flex items-center gap-2 bg-surface-800/90 hover:bg-surface-700 backdrop-blur-md border border-slate-700/70 rounded-xl px-3.5 py-2 text-xs font-medium text-slate-200 shadow-xl transition active:scale-95', { hidden: sidebarOpen }]}>
  <svg class="w-4 h-4 text-sky-400" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4"/></svg>
  Controls
</button>

<!-- Non-blocking Toast Message Box (replaces alert) -->
<div id="toast" class={['pointer-events-none fixed top-16 left-1/2 -translate-x-1/2 z-50 transition-opacity duration-300 bg-surface-800/95 border border-slate-600/80 text-slate-100 text-xs font-medium px-4 py-2 rounded-xl shadow-2xl', { 'opacity-0': !sim.toast }]} role="status">{sim.toast}</div>
