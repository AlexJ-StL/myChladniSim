<script>
  import { sim, MAX_SOURCES, SOURCE_COLORS, addSource } from './simulation.svelte.js';

  const modeLabels = ['±Z (Field)', '|Z| ≈ 0 (Nodes)', '|Z| (Energy)'];
  const active = $derived(sim.sources[sim.selectedIndex]);
  const degrees = $derived(Math.round(active.phase * 180 / Math.PI));
  const totalAmp = $derived(sim.sources.reduce((sum, source) => sum + source.amp, 0));
  const drafts = $state({});

  function removeSelectedSource() {
    if (sim.sources.length <= 1) return;
    sim.sources.splice(sim.selectedIndex, 1);
    sim.selectedIndex = Math.max(0, sim.selectedIndex - 1);
  }

  function editCoordinate(axis, input) {
    // Keep partially typed decimals intact while updating the pin at full precision.
    drafts[axis] = input.value;
    if (Number.isFinite(input.valueAsNumber)) {
      active[axis] = Math.max(0, Math.min(1, input.valueAsNumber));
    }
  }
</script>

<section class="space-y-3 pt-1 border-t border-slate-700/50">
  <div class="flex items-center justify-between">
    <h3 class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">
      Focal Sources (<span id="sidebarSourceCount">{sim.sources.length}</span>/{MAX_SOURCES})
    </h3>
    <button id="addSourceBtn" onclick={() => addSource()} class="flex items-center gap-1 px-2 py-1 rounded-md bg-emerald-500/15 hover:bg-emerald-500/25 text-emerald-300 border border-emerald-500/30 text-[11px] font-medium transition">
      <svg class="w-3 h-3" fill="none" stroke="currentColor" stroke-width="2.5" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M12 4v16m8-8H4"/></svg>
      Add
    </button>
  </div>

  <div id="sourceList" class="flex flex-wrap gap-1.5 max-h-28 overflow-y-auto pr-1">
    {#each sim.sources as source, i (source)}
      {const selected = $derived(sim.selectedIndex === i)}
      <button
        aria-pressed={selected}
        onclick={() => sim.selectedIndex = i}
        class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-[11px] font-mono font-medium border transition {selected
          ? 'bg-surface-600 border-sky-400/70 text-white shadow'
          : 'bg-surface-900/50 border-slate-700/70 text-slate-400 hover:text-slate-200 hover:bg-surface-700'}"
      >
        <span class="w-2 h-2 rounded-full" style:background={SOURCE_COLORS[i]}></span>S{i + 1}
      </button>
    {/each}
  </div>

  <div class="bg-surface-700/50 border border-slate-600/50 rounded-xl p-3 space-y-3">
    <div class="flex items-center justify-between border-b border-slate-600/40 pb-2">
      <div class="flex items-center gap-2">
        <span id="editorColorDot" class="w-3 h-3 rounded-full shadow" style:background-color={SOURCE_COLORS[sim.selectedIndex]}></span>
        <span id="editorTitle" class="text-xs font-semibold text-slate-100">Source {sim.selectedIndex + 1}</span>
      </div>
      <button id="removeSourceBtn" onclick={removeSelectedSource} disabled={sim.sources.length <= 1} class="text-[11px] text-rose-400 hover:text-rose-300 hover:bg-rose-500/15 px-2 py-0.5 rounded transition disabled:opacity-40 disabled:pointer-events-none">
        Remove
      </button>
    </div>

    <div>
      <div class="flex justify-between text-[11px] mb-1">
        <label for="freqSlider" class="text-slate-300">Frequency (k)</label>
        <span id="freqVal" class="font-mono text-sky-300">{active.freq.toFixed(1)}</span>
      </div>
      <input id="freqSlider" type="range" min="4" max="110" step="0.5" bind:value={active.freq} class="w-full" />
    </div>

    <div>
      <div class="flex justify-between text-[11px] mb-1">
        <label for="ampSlider" class="text-slate-300">Amplitude (A)</label>
        <span id="ampVal" class="font-mono text-sky-300">{active.amp.toFixed(2)}</span>
      </div>
      <input id="ampSlider" type="range" min="0" max="2.5" step="0.05" bind:value={active.amp} class="w-full" />
    </div>

    <div>
      <div class="flex justify-between text-[11px] mb-1">
        <label for="phaseSlider" class="text-slate-300">Phase Offset (φ)</label>
        <span id="phaseVal" class="font-mono text-sky-300">{degrees}°</span>
      </div>
      <input id="phaseSlider" type="range" min="0" max="360" step="1" value={degrees} class="w-full"
        oninput={(event) => active.phase = event.currentTarget.valueAsNumber * Math.PI / 180} />
    </div>

    <div class="grid grid-cols-2 gap-2 pt-1">
      {#each ['x', 'y'] as axis}
        {const label = $derived(axis.toUpperCase())}
        <div>
          <label for="pos{label}Input" class="block text-[10px] font-mono text-slate-400 mb-1">{label} (0.0 – 1.0)</label>
          <input
            id="pos{label}Input" type="number" min="0" max="1" step="0.01"
            class="w-full bg-surface-900/70 border border-slate-600/70 rounded-md px-2 py-1 text-xs font-mono text-slate-100 focus:outline-none focus:ring-1 focus:ring-sky-500"
            value={drafts[axis] ?? active[axis].toFixed(2)}
            oninput={(event) => editCoordinate(axis, event.currentTarget)}
            onblur={() => delete drafts[axis]}
          />
        </div>
      {/each}
    </div>
  </div>
</section>

<section class="space-y-2 pt-3 border-t border-slate-700/50">
  <div class="flex items-center justify-between">
    <h3 class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">Live Wave Equation</h3>
    <span id="equationModeLabel" class="text-[10px] font-mono text-sky-400">{modeLabels[sim.mode]}</span>
  </div>
  <div class="bg-surface-900/75 border border-slate-700/60 rounded-xl p-2.5 font-mono text-[10px] leading-relaxed text-slate-300 space-y-2">
    <div class="text-slate-400 border-b border-slate-800 pb-1.5">
      Z(x,y,t) = <span class="text-sky-300">1/ΣA</span> · Σ Aᵢ·sin(kᵢ·dᵢ − ωᵢt + φᵢ)
    </div>
    <div id="liveEquationBody" class="max-h-32 overflow-y-auto space-y-1 pr-1 break-all">
      {#each sim.sources as source, i (source)}
        <div class="px-1.5 py-0.5 {i === sim.selectedIndex ? 'bg-surface-700/70 rounded' : ''}">
          <span class="font-semibold" style:color={SOURCE_COLORS[i]}>{i === 0 ? '' : '+'} S{i + 1}:</span>
          <span class="text-slate-200">{source.amp.toFixed(2)}·sin({source.freq.toFixed(1)}·√[(x−{source.x.toFixed(2)})²+(y−{source.y.toFixed(2)})²] − ωt{source.phase === 0 ? '' : ' + ' + source.phase.toFixed(2)})</span>
        </div>
      {/each}
      <div class="text-slate-500 pt-1 border-t border-slate-800/80 px-1.5">ΣA = {totalAmp.toFixed(2)} (normalization)</div>
    </div>
  </div>
</section>
