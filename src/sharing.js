import { sim, MAX_SOURCES, showToast } from './simulation.svelte.js';
import { restoreEffects } from './effects.js';

// Safely validate external music links (only http/https allowed)
export function getSafeUrl(raw) {
  if (!raw) return '';
  try {
    const u = new URL(raw.trim());
    return (u.protocol === 'https:' || u.protocol === 'http:') ? u.href : '';
  } catch (_) {
    return '';
  }
}

// --- URL-Hash Pattern Sharing ---
function encodePatternToHash() {
  const payload = {
    m: sim.mode,
    p: sim.palette,
    s: Number(sim.sharpness.toFixed(2)),
    b: sim.bpm,
    sub: sim.subdivision,
    sync: sim.bpmSync ? 1 : 0,
    spd: Number(sim.speed.toFixed(1)),
    src: sim.sources.map(src => [
      Number(src.x.toFixed(3)),
      Number(src.y.toFixed(3)),
      Number(src.freq.toFixed(1)),
      Number(src.amp.toFixed(2)),
      Number(src.phase.toFixed(2))
    ])
  };
  if (sim.surface) payload.surface = true;
  if (sim.effects.length) payload.fx = sim.effects;
  if (sim.bypassEffects) payload.bypassEffects = true;
  if (sim.trackName && sim.trackName.trim()) {
    payload.tn = sim.trackName.trim().slice(0, 80);
  }
  if (sim.trackUrl && sim.trackUrl.trim()) {
    payload.tu = sim.trackUrl.trim().slice(0, 250);
  }
  const json = JSON.stringify(payload);
  const b64 = btoa(unescape(encodeURIComponent(json)))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '');
  return `#p=${b64}`;
}

function decodePatternFromHash() {
  const hash = window.location.hash || '';
  if (!hash.startsWith('#p=')) return false;
  try {
    let b64 = hash.slice(3).replace(/-/g, '+').replace(/_/g, '/');
    while (b64.length % 4) b64 += '=';
    const json = decodeURIComponent(escape(atob(b64)));
    const data = JSON.parse(json);
    if (!data || !Array.isArray(data.src) || data.src.length === 0) return false;

    // NOTE: use Number.isFinite instead of `|| default` so legitimate
    // 0 values (e.g. amp=0, x=0) are preserved instead of replaced.
    const numOr = (v, dflt) => { const n = Number(v); return Number.isFinite(n) ? n : dflt; };
    sim.sources = data.src.slice(0, MAX_SOURCES).map(arr => {
      const a = Array.isArray(arr) ? arr : [];
      return {
        x: Math.max(0, Math.min(1, numOr(a[0], 0.5))),
        y: Math.max(0, Math.min(1, numOr(a[1], 0.5))),
        freq: Math.max(4, Math.min(110, numOr(a[2], 28))),
        amp: Math.max(0, Math.min(2.5, numOr(a[3], 1))),
        phase: numOr(a[4], 0)
      };
    });
    if (typeof data.m === 'number') sim.mode = Math.max(0, Math.min(2, data.m));
    if (typeof data.p === 'number') sim.palette = Math.max(0, Math.min(7, data.p));
    if (typeof data.s === 'number') sim.sharpness = Math.max(0.03, Math.min(0.45, data.s));
    if (typeof data.b === 'number') sim.bpm = Math.max(60, Math.min(200, Math.round(data.b)));
    if (typeof data.sub === 'number' && [0.25, 0.5, 1, 2, 4].includes(data.sub)) sim.subdivision = data.sub;
    if (typeof data.sync === 'number') sim.bpmSync = data.sync === 1;
    if (typeof data.spd === 'number' && Number.isFinite(data.spd)) sim.speed = Math.max(0, Math.min(4, data.spd));
    sim.trackName = typeof data.tn === 'string' ? data.tn.slice(0, 80) : '';
    sim.trackUrl = typeof data.tu === 'string' ? data.tu.slice(0, 250) : '';
    sim.surface = data.surface === true;
    sim.effects = restoreEffects(data.fx);
    sim.bypassEffects = sim.effects.length > 0 && data.bypassEffects === true;
    sim.selectedIndex = 0;
    return true;
  } catch (err) {
    console.warn('Could not decode pattern hash:', err);
    return false;
  }
}

export function copyShareLink() {
  const hash = encodePatternToHash();
  try {
    window.history.replaceState(null, '', hash);
  } catch (_) {
    window.location.hash = hash;
  }
  const url = window.location.href;
  // Use execCommand('copy') for reliable iFrame/sandbox compatibility
  const ta = document.createElement('textarea');
  ta.value = url;
  ta.style.position = 'fixed';
  ta.style.opacity = '0';
  document.body.appendChild(ta);
  ta.focus();
  ta.select();
  try {
    const copied = document.execCommand('copy');
    showToast(copied ? 'Link copied! Share this URL to send your pattern.' : 'Pattern URL updated in the address bar — copy it from there.');
  } catch (err) {
    showToast('Pattern URL updated in address bar.');
  }
  document.body.removeChild(ta);
}

export const loadedFromHash = decodePatternFromHash();
