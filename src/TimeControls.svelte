<script>
  import { onDestroy } from 'svelte';
  import { sim } from './simulation.svelte.js';
  import Subdivision from './Subdivision.svelte';

  let { synced, togglePlay } = $props();
  let draft = $state();
  let flash = $state(false);
  let beatPhase = 0;
  let timer;
  const taps = [];

  function flashBeat() {
    flash = true;
    clearTimeout(timer);
    timer = setTimeout(() => flash = false, 90);
  }

  onDestroy(() => clearTimeout(timer));

  export function advance(dt) {
    if (!sim.playing) return 0;
    if (!sim.bpmSync) return dt * sim.speed;
    const beats = dt * sim.bpm / 60;
    beatPhase += beats;
    if (beatPhase >= 1) {
      beatPhase %= 1;
      flashBeat();
    }
    return beats * sim.subdivision;
  }

  function clampBpm(value) {
    return Math.max(60, Math.min(200, Math.round(value)));
  }

  function editBpm(input) {
    draft = input.value;
    if (Number.isFinite(input.valueAsNumber)) sim.bpm = clampBpm(input.valueAsNumber);
  }

  function tapTempo() {
    const now = performance.now();
    if (now - taps.at(-1) > 2000) taps.length = 0;
    taps.push(now);
    if (taps.length > 6) taps.shift();
    flashBeat();
    if (taps.length < 2) return;
    const averageMs = (now - taps[0]) / (taps.length - 1);
    sim.bpm = clampBpm(60000 / averageMs);
  }
</script>

<!-- Section: Animation & BPM Sync -->
<section class="space-y-2.5 pt-1 border-t border-slate-700/50">
  <div id="timeControls" class={['flex items-center justify-between', { hidden: synced }]}>
    <h3 class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">Time & BPM Sync</h3>
    <div class="flex items-center gap-2">
      <!-- Toggle BPM Sync On/Off -->
      <button id="bpmSyncToggle" onclick={() => sim.bpmSync = !sim.bpmSync} title="Toggle BPM Sync vs Free Speed" class="text-[10px] font-mono font-medium px-2 py-1 rounded-md border transition {sim.bpmSync
        ? 'bg-emerald-500/15 border-emerald-500/40 text-emerald-300'
        : 'bg-surface-700 border-slate-600 text-slate-400 hover:text-slate-200'}">
        BPM: {sim.bpmSync ? 'ON' : 'OFF'}
      </button>
      <button id="playToggleBtn" onclick={togglePlay} class="text-[11px] font-medium px-2.5 py-1 rounded-md bg-sky-500/15 hover:bg-sky-500/25 text-sky-300 border border-sky-500/30 transition">
        {sim.playing ? 'Pause' : 'Play'}
      </button>
    </div>
  </div>

  <!-- BPM Sync Control Box -->
  <div id="bpmControlBox" class={['bg-surface-700/40 rounded-lg p-2.5 border border-slate-700/40 space-y-2.5', { hidden: synced || !sim.bpmSync }]}>
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <span id="beatLed" class={['beat-led inline-block w-2.5 h-2.5 rounded-full bg-slate-600', { flash }]}></span>
        <span class="text-[11px] text-slate-300 font-medium">Tempo</span>
      </div>
      <div class="flex items-center gap-1.5">
        <input id="bpmInput" type="number" min="60" max="200" step="1" aria-label="Tempo in BPM" value={draft ?? sim.bpm}
          oninput={(e) => editBpm(e.currentTarget)} onblur={() => draft = undefined} class="w-14 bg-surface-900/70 border border-slate-600/70 rounded-md px-1.5 py-0.5 text-xs font-mono text-sky-300 text-center focus:outline-none focus:ring-1 focus:ring-sky-500" />
        <span class="text-[10px] font-mono text-slate-400">BPM</span>
      </div>
    </div>

    <input id="bpmSlider" type="range" min="60" max="200" step="1" aria-label="Tempo" bind:value={sim.bpm} class="w-full" />

    <div id="manualRateSlot" class="flex items-center gap-1.5">
      <button id="tapTempoBtn" onclick={tapTempo} class="flex-1 py-1.5 rounded-md bg-surface-600/80 hover:bg-surface-600 border border-slate-600/70 text-[11px] font-medium text-slate-100 transition active:scale-95">
        Tap Tempo
      </button>
      {#if !synced}<Subdivision />{/if}
    </div>
  </div>

  <!-- Paired Track (Included in Share Link) -->
  <div class="bg-surface-700/40 rounded-lg p-2.5 border border-slate-700/40 space-y-2">
    <div class="flex items-center justify-between">
      <span class="text-[11px] text-slate-300 font-medium">♪ Paired Track <span class="text-slate-400 font-normal">(included in share links)</span></span>
    </div>
    <input id="trackNameInput" bind:value={sim.trackName} type="text" maxlength="80" placeholder="Artist – Song Title" class="w-full bg-surface-900/70 border border-slate-600/70 rounded-md px-2 py-1 text-xs text-slate-100 placeholder-slate-500 focus:outline-none focus:ring-1 focus:ring-sky-500" />
    <input id="trackUrlInput" bind:value={sim.trackUrl} type="url" maxlength="250" placeholder="Spotify / YouTube URL (optional)" class="w-full bg-surface-900/70 border border-slate-600/70 rounded-md px-2 py-1 text-xs font-mono text-slate-200 placeholder-slate-500 focus:outline-none focus:ring-1 focus:ring-sky-500" />
  </div>

  <!-- Free-Running Speed Slider -->
  <div id="freeSpeedBox" class={['bg-surface-700/40 rounded-lg p-2.5 border border-slate-700/40', { hidden: synced || sim.bpmSync }]}>
    <div class="flex justify-between items-center mb-1.5">
      <label for="speedSlider" class="text-[11px] text-slate-300">Free Speed</label>
      <span id="speedVal" class="text-[11px] font-mono text-sky-400">{sim.speed.toFixed(1)}×</span>
    </div>
    <input id="speedSlider" type="range" min="0" max="4" step="0.1" bind:value={sim.speed} class="w-full" />
  </div>
</section>
