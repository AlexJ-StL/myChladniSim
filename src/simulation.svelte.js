export const MAX_SOURCES = 16;

// Distinct accent colors for source pins so users can track them visually
export const SOURCE_COLORS = [
  '#38bdf8', '#f59e0b', '#34d399', '#fb7185',
  '#a78bfa', '#facc15', '#2dd4bf', '#f472b6',
  '#60a5fa', '#fb923c', '#4ade80', '#e879f9',
  '#22d3ee', '#f87171', '#a3e635', '#c084fc'
];

// --- Application State ---
export const sim = $state({
  sources: [
    { x: 0.35, y: 0.50, freq: 28.0, amp: 1.0, phase: 0.0 },
    { x: 0.65, y: 0.50, freq: 28.0, amp: 1.0, phase: 0.0 }
  ],
  effects: [],
  bypassEffects: false,
  selectedIndex: 0,
  playing: true,
  speed: 1.0,
  bpmSync: true,
  bpm: 128,
  subdivision: 1.0,
  surface: false,
  mode: 1,         // 0 = Wave Field, 1 = Nodal Map (Chladni Sand), 2 = Interference Energy
  palette: 0,      // 0..7
  sharpness: 0.14, // Controls width of Chladni nodal sand lines
  trebleWidth: false,
  liveWidth: null,
  showPins: true,
  toast: '',
  trackName: '',
  trackUrl: ''
});

let toastTimer;
export function showToast(message) {
  sim.toast = message;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => sim.toast = '', 2200);
}

export function addSource(x = 0.5, y = 0.5) {
  if (sim.sources.length >= MAX_SOURCES) {
    showToast(`Maximum of ${MAX_SOURCES} wave sources reached.`);
    return;
  }
  // Slight random offset if adding via button
  const jitterX = (x === 0.5 && y === 0.5) ? (Math.random() - 0.5) * 0.25 : 0;
  const jitterY = (x === 0.5 && y === 0.5) ? (Math.random() - 0.5) * 0.25 : 0;
  sim.sources.push({
    x: Math.max(0.05, Math.min(0.95, x + jitterX)),
    y: Math.max(0.05, Math.min(0.95, y + jitterY)),
    freq: 28.0,
    amp: 1.0,
    phase: 0.0
  });
  sim.selectedIndex = sim.sources.length - 1;
  showToast(`Added Source ${sim.sources.length}`);
}

export function applyPreset(name) {
  if (name === 'dipole') {
    sim.sources = [
      { x: 0.36, y: 0.50, freq: 30, amp: 1.0, phase: 0 },
      { x: 0.64, y: 0.50, freq: 30, amp: 1.0, phase: Math.PI }
    ];
    sim.mode = 1;
  } else if (name === 'quadrupole') {
    sim.sources = [
      { x: 0.50, y: 0.24, freq: 34, amp: 1.0, phase: 0 },
      { x: 0.30, y: 0.68, freq: 34, amp: 1.0, phase: 0 },
      { x: 0.70, y: 0.68, freq: 34, amp: 1.0, phase: 0 }
    ];
    sim.mode = 1;
  } else if (name === 'square') {
    sim.sources = [
      { x: 0.28, y: 0.25, freq: 36, amp: 1.0, phase: 0 },
      { x: 0.72, y: 0.25, freq: 36, amp: 1.0, phase: Math.PI },
      { x: 0.28, y: 0.75, freq: 36, amp: 1.0, phase: Math.PI },
      { x: 0.72, y: 0.75, freq: 36, amp: 1.0, phase: 0 }
    ];
    sim.mode = 1;
  } else if (name === 'beat') {
    sim.sources = [
      { x: 0.34, y: 0.50, freq: 26, amp: 1.0, phase: 0 },
      { x: 0.66, y: 0.50, freq: 29, amp: 1.0, phase: 0 }
    ];
    sim.mode = 1;
    sim.playing = true;
  }
  sim.selectedIndex = 0;
  showToast(`Preset loaded: ${name.charAt(0).toUpperCase() + name.slice(1)}`);
}
