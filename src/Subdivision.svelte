<script>
  import { sim } from './simulation.svelte.js';
</script>

<select id="subdivisionSelect" bind:value={sim.subdivision} title="Beat Subdivision" class="bg-surface-900/70 border border-slate-600/70 rounded-md px-2 py-1.5 text-[11px] font-mono text-sky-300 focus:outline-none focus:ring-1 focus:ring-sky-500 cursor-pointer">
  <option value={0.25}>1/4×</option>
  <option value={0.5}>1/2×</option>
  <option value={1}>1×</option>
  <option value={2}>2×</option>
  <option value={4}>4×</option>
</select>
