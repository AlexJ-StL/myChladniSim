export const MAX_EFFECTS = 8;

const percent = value => Math.round(value * 100) + '%';
const pixels = value => value + ' px';
const degrees = value => value + '°';
const radians = value => value * Math.PI / 180;
const mix = (initial = 1) => ({
  key: 'mix', label: 'Mix', min: 0, max: 1, step: 0.01, initial, format: percent
});

export const definitions = {
  echo: {
    name: 'Luminance Echo',
    controls: [
      { key: 'threshold', label: 'Threshold', min: 0, max: 1, step: 0.01, initial: 0.55, format: percent,
        hint: 'Only bright areas leave a trail. Lower the threshold to include darker colors.' },
      { key: 'decay', label: 'Decay', min: 0.05, max: 3, step: 0.05, initial: 0.8, format: v => v.toFixed(2) + ' s',
        hint: 'Time for an echo to fade to 10% brightness.' },
      { key: 'delay', label: 'Delay', min: 0, max: 500, step: 10, initial: 0, format: v => v + ' ms',
        hint: 'Use 0 ms for a smooth trail. Increase to space out the afterimages.' },
      mix(0.75)
    ],
    pack: e => [1, e.mix, e.threshold, e.decay, e.delay / 1000]
  },
  pixelate: {
    name: 'Pixelate',
    controls: [
      { key: 'size', label: 'Block size', min: 1, max: 100, step: 1, initial: 12, format: pixels },
      mix()
    ],
    pack: (e, scale) => [2, e.mix, Math.max(1, Math.round(e.size * scale)), 0, 0]
  },
  halftone: {
    name: 'Color Halftone',
    controls: [
      { key: 'spacing', label: 'Spacing', min: 2, max: 60, step: 1, initial: 8, format: pixels },
      { key: 'angle', label: 'Angle', min: 0, max: 180, step: 1, initial: 15, format: degrees },
      mix()
    ],
    pack: (e, scale) => [3, e.mix, Math.max(2, e.spacing * scale), radians(e.angle), 0]
  },
  kaleidoscope: {
    name: 'Kaleidoscope',
    controls: [
      { key: 'segments', label: 'Segments', min: 2, max: 24, step: 1, initial: 6, format: String },
      { key: 'rotation', label: 'Rotation', min: 0, max: 360, step: 1, initial: 0, format: degrees },
      { key: 'zoom', label: 'Zoom', min: 0.5, max: 3, step: 0.05, initial: 1, format: v => v.toFixed(2) + '×' },
      mix()
    ],
    pack: e => [4, e.mix, e.segments, radians(e.rotation), e.zoom]
  }
};

export function createEffect(type, values = {}) {
  const effect = { type, enabled: values.enabled !== false };
  for (const { key, min, max, step, initial } of definitions[type].controls) {
    const value = Number.isFinite(values[key]) ? values[key] : initial;
    const clamped = Math.max(min, Math.min(max, value));
    effect[key] = Number((min + Math.round((clamped - min) / step) * step).toFixed(2));
  }
  return effect;
}

export function restoreEffects(entries) {
  if (!Array.isArray(entries)) return [];
  return entries.slice(0, MAX_EFFECTS)
    .filter(e => typeof e?.type === 'string' && Object.hasOwn(definitions, e.type))
    .map(e => createEffect(e.type, e));
}

export function packEffects(active, scale) {
  return new Float32Array(active.flatMap(e => definitions[e.type].pack(e, scale)));
}
