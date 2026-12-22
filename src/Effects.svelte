<script>
  import { tick } from 'svelte';
  import { sim } from './simulation.svelte.js';
  import { MAX_EFFECTS, definitions, createEffect } from './effects.js';

  let list;

  async function addEffect(type) {
    if (sim.effects.length >= MAX_EFFECTS) return;
    sim.effects.push(createEffect(type));
    await tick();
    list.lastElementChild.scrollIntoView({ block: 'nearest' });
  }

  function remove(index) {
    sim.effects.splice(index, 1);
    if (!sim.effects.length) sim.bypassEffects = false;
  }

  async function move(index, offset) {
    const [effect] = sim.effects.splice(index, 1);
    sim.effects.splice(index + offset, 0, effect);
    await tick();
    list.children[index + offset].scrollIntoView({ block: 'nearest' });
  }
</script>

<div class="p-3 space-y-2">
  <h3 class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">Add effect</h3>
  <div class="grid grid-cols-2 gap-2">
    {#each Object.entries(definitions) as [type, entry]}
      <button data-add-effect={type} aria-label="Add {entry.name}" onclick={() => addEffect(type)}
        disabled={sim.effects.length >= MAX_EFFECTS}
        class="flex items-center gap-1.5 rounded-lg p-2 border border-slate-700/60 bg-surface-700 text-[11px] font-medium text-slate-100 hover:bg-surface-600 hover:border-sky-500/60 disabled:opacity-40 disabled:pointer-events-none">
        <svg class="h-5 w-5 shrink-0" viewBox="0 0 24 24" aria-hidden="true">
          {#if type === 'echo'}
            {#each [6, 12, 18] as x, i}
              <circle cx={x} cy="12" r="5" fill="none" stroke="#7dd3fc" stroke-width="2" opacity={(i + 1) / 3} />
            {/each}
          {:else if type === 'pixelate'}
            <path fill="#c4b5fd" d="M2 2h9v9H2zM13 13h9v9h-9z"/>
            <path fill="#8b5cf6" d="M13 2h9v9h-9zM2 13h9v9H2z"/>
          {:else if type === 'halftone'}
            {#each ['#fb7185', '#34d399', '#38bdf8'] as color, i}
              {#each [5, 12, 19] as y, j}
                <circle cx={5 + i * 7} cy={y} r={3.3 - j * 0.8} fill={color}/>
              {/each}
            {/each}
          {:else if type === 'kaleidoscope'}
            {#each [0, 60, 120, 180, 240, 300] as angle}
              <path transform="rotate({angle} 12 12)" fill="#fbbf24" d="M12 1 15 6 12 11 9 6Z"/>
            {/each}
          {/if}
        </svg>
        {entry.name}
        <span aria-hidden="true" class="ml-auto text-sm text-slate-400">+</span>
      </button>
    {/each}
  </div>
</div>

<section class="min-h-[10rem] flex flex-col border-t border-slate-700/50 px-3 pt-3" aria-labelledby="effectsTitle">
  <div class="flex items-center justify-between">
    <h3 id="effectsTitle" class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">
      Effect chain <span class="font-mono ml-1">{sim.effects.length}/{MAX_EFFECTS}</span>
    </h3>
    {#if sim.effects.length}
      <label class={['flex items-center gap-1.5 text-xs cursor-pointer', sim.bypassEffects ? 'text-amber-300' : 'text-slate-300']}>
        <input type="checkbox" id="bypassEffects" bind:checked={sim.bypassEffects} class="accent-amber-400" />
        Bypass all
      </label>
    {/if}
  </div>

  <div bind:this={list} class="overflow-y-auto space-y-2 py-3">
    {#each sim.effects as effect, i (effect)}
      {const entry = $derived(definitions[effect.type])}
      <div role="group" aria-label="{entry.name} {i + 1}" class="scroll-mb-3 bg-surface-700/40 rounded-lg p-2.5 border border-slate-700/40 space-y-2">
        <div class="flex items-center justify-between">
          <label class="flex items-center gap-1.5 text-xs font-medium text-slate-200 cursor-pointer">
            <input type="checkbox" bind:checked={effect.enabled} class="accent-sky-400" />
            <span class="font-mono text-slate-400">{i + 1}</span> {entry.name}
          </label>
          <div class="flex items-center gap-1">
            <button aria-label="Move up" title="Move up" disabled={i === 0} onclick={() => move(i, -1)}
              class="p-1 rounded text-slate-300 hover:bg-slate-700 disabled:opacity-30 disabled:pointer-events-none">
              <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="m6 15 6-6 6 6"/></svg>
            </button>
            <button aria-label="Move down" title="Move down" disabled={i === sim.effects.length - 1} onclick={() => move(i, 1)}
              class="p-1 rounded text-slate-300 hover:bg-slate-700 disabled:opacity-30 disabled:pointer-events-none">
              <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="m6 9 6 6 6-6"/></svg>
            </button>
            <button onclick={() => remove(i)} class="text-[11px] text-rose-400 hover:text-rose-300 hover:bg-rose-500/15 px-1.5 py-1 rounded">Remove</button>
          </div>
        </div>

        <fieldset disabled={!effect.enabled} class="grid min-w-0 grid-cols-2 gap-x-4 gap-y-2 disabled:opacity-50">
          {#each entry.controls as control}
            <label title={control.hint} class="min-w-0 last:odd:col-span-2">
              <span class="flex justify-between text-[11px] text-slate-300">
                {control.label}
                <span aria-hidden="true" class="font-mono text-sky-300">{control.format(effect[control.key])}</span>
              </span>
              <input type="range" min={control.min} max={control.max} step={control.step} class="block w-full h-5"
                bind:value={effect[control.key]} aria-valuetext={control.format(effect[control.key])} />
            </label>
          {/each}
        </fieldset>
      </div>
    {:else}
      <p class="rounded-lg border border-dashed border-slate-700 p-4 text-center text-xs leading-5 text-slate-400">
        Pick an effect above to start.<br />Effects run from top to bottom.
      </p>
    {/each}
  </div>
</section>
