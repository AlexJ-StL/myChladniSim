<script>
  import { sim, SOURCE_COLORS } from './simulation.svelte.js';

  let overlay;

  function startDrag(event, index) {
    event.stopPropagation();
    sim.selectedIndex = index;
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  function drag(event, source) {
    // The browser releases capture on pointerup or pointercancel.
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const rect = overlay.getBoundingClientRect();
    source.x = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    source.y = Math.max(0, Math.min(1, (event.clientY - rect.top) / rect.height));
  }
</script>

<div id="pinsOverlay" bind:this={overlay} class="absolute inset-0 pointer-events-none overflow-hidden">
  {#if sim.showPins}
    {#each sim.sources as source, i (source)}
      {const selected = $derived(sim.selectedIndex === i)}
      {const color = $derived(SOURCE_COLORS[i])}
      <button
        data-index={i}
        aria-label="Select source {i + 1}"
        aria-pressed={selected}
        class="pointer-events-auto absolute -translate-x-1/2 -translate-y-1/2 flex items-center justify-center cursor-grab active:cursor-grabbing"
        style:left="{source.x * 100}%"
        style:top="{source.y * 100}%"
        style:z-index={selected ? 25 : 15}
        onclick={() => sim.selectedIndex = i}
        onpointerdown={(event) => startDrag(event, i)}
        onpointermove={(event) => drag(event, source)}
      >
        {#if selected}
          <span class="pin-active-ring absolute w-8 h-8 rounded-full border-2" style:border-color={color}></span>
        {/if}
        <span
          class="relative flex items-center justify-center rounded-full font-mono font-bold text-[10px] transition-transform duration-100 {selected
            ? 'w-7 h-7 scale-110 ring-2 ring-white/90 shadow-lg'
            : 'w-6 h-6 opacity-85 hover:opacity-100 hover:scale-110 ring-1 ring-black/60'}"
          style:background-color={selected ? color : '#0f172a'}
          style:color={selected ? '#020617' : color}
          style:border="2px solid {color}"
          style:box-shadow="0 0 12px {color}66"
        >
          {i + 1}
        </span>
      </button>
    {/each}
  {/if}
</div>
