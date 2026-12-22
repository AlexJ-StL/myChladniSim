<script>
  import { sim, applyPreset } from './simulation.svelte.js';

  const modes = [
    { id: 1, label: 'Nodal Map (Chladni Sand)', formula: '|Z| ≈ 0' },
    { id: 0, label: 'Wave Field', formula: '±Z' },
    { id: 2, label: 'Interference Energy', formula: '|Z|' }
  ];
</script>

<!-- Section: Presets -->
<section class="pt-1 border-t border-slate-700/50">
  <div class="flex items-center justify-between mb-2">
    <h3 class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">Quick Presets</h3>
  </div>
  <div class="grid grid-cols-2 gap-1.5">
    <button data-preset="dipole" onclick={() => applyPreset('dipole')} class="preset-btn px-2.5 py-2 rounded-lg bg-surface-700/70 hover:bg-surface-600 border border-slate-700/70 text-xs font-medium text-slate-200 transition text-left flex items-center gap-1.5">
      <span class="w-2 h-2 rounded-full bg-sky-400"></span> Dipole
    </button>
    <button data-preset="quadrupole" onclick={() => applyPreset('quadrupole')} class="preset-btn px-2.5 py-2 rounded-lg bg-surface-700/70 hover:bg-surface-600 border border-slate-700/70 text-xs font-medium text-slate-200 transition text-left flex items-center gap-1.5">
      <span class="w-2 h-2 rounded-full bg-amber-400"></span> Quad Triangle
    </button>
    <button data-preset="square" onclick={() => applyPreset('square')} class="preset-btn px-2.5 py-2 rounded-lg bg-surface-700/70 hover:bg-surface-600 border border-slate-700/70 text-xs font-medium text-slate-200 transition text-left flex items-center gap-1.5">
      <span class="w-2 h-2 rounded-full bg-emerald-400"></span> 4-Corner Sq
    </button>
    <button data-preset="beat" onclick={() => applyPreset('beat')} class="preset-btn px-2.5 py-2 rounded-lg bg-surface-700/70 hover:bg-surface-600 border border-slate-700/70 text-xs font-medium text-slate-200 transition text-left flex items-center gap-1.5">
      <span class="w-2 h-2 rounded-full bg-rose-400"></span> Harmonic Beat
    </button>
  </div>
</section>

<!-- Section: Visualization & Color -->
<section class="space-y-3 pt-1 border-t border-slate-700/50">
  <div>
    <h3 class="block text-[11px] font-semibold uppercase tracking-wider text-slate-400 mb-2">Visualization Mode</h3>
    <div class="grid grid-cols-1 gap-1.5">
      {#each modes as mode}
        <button
          data-mode={mode.id}
          aria-pressed={sim.mode === mode.id}
          onclick={() => sim.mode = mode.id}
          class="mode-btn flex items-center justify-between px-3 py-2 rounded-lg border text-xs font-medium transition {sim.mode === mode.id
            ? 'bg-sky-500/20 border-sky-500/50 text-sky-200'
            : 'bg-surface-700/40 border-slate-700/60 text-slate-300 hover:bg-surface-700'}"
        >
          <span>{mode.label}</span>
          <span class="text-[10px] font-mono opacity-70">{mode.formula}</span>
        </button>
      {/each}
    </div>
  </div>

  <!-- Nodal Line Sharpness (visible in Chladni mode) -->
  <div id="sharpnessControl" class={['bg-surface-700/40 rounded-lg p-2.5 border border-slate-700/40', { hidden: sim.mode !== 1 }]}>
    <div class="flex justify-between items-center mb-1.5">
      <label for="sharpnessSlider" class="text-[11px] text-slate-300">Sand Line Width</label>
      <span id="sharpnessVal" class="text-[11px] font-mono text-sky-400">{sim.sharpness.toFixed(2)}</span>
    </div>
    <input id="sharpnessSlider" type="range" min="0.03" max="0.45" step="0.01" bind:value={sim.sharpness} class="w-full" />
    <div class="flex items-center justify-between gap-2">
      <label class="flex items-center gap-1.5 text-xs text-slate-200 cursor-pointer">
        <input id="trebleWidth" bind:checked={sim.trebleWidth} type="checkbox" /> Highs control width
      </label>
      <span id="trebleWidthValue" class="text-[11px] font-mono text-sky-300">
        {#if sim.trebleWidth}
          {sim.liveWidth == null ? 'Play a track' : `Live ${sim.liveWidth.toFixed(2)}`}
        {/if}
      </span>
    </div>
  </div>

  <!-- Color Palette Selector -->
  <div>
    <label for="paletteSelect" class="block text-[11px] font-semibold uppercase tracking-wider text-slate-400 mb-1.5">Color Palette</label>
    <select id="paletteSelect" bind:value={sim.palette} class="w-full bg-surface-700 border border-slate-600/80 rounded-lg px-2.5 py-2 text-xs font-medium text-slate-100 focus:outline-none focus:ring-2 focus:ring-sky-500/60 cursor-pointer">
      <option value={0}>Classic Chladni (Obsidian / Gold)</option>
      <option value={1}>Viridis</option>
      <option value={2}>Plasma</option>
      <option value={3}>Inferno</option>
      <option value={4}>Magma</option>
      <option value={5}>Electric Cyan</option>
      <option value={6}>Neon Sunset</option>
      <option value={7}>Monochrome</option>
    </select>
  </div>
</section>
