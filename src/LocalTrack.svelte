<script>
  import { onMount } from 'svelte';
  import { sim, showToast } from './simulation.svelte.js';
  import { loadedFromHash } from './sharing.js';
  import { accessTrackStore, canPlayTrack } from './track.js';
  import Subdivision from './Subdivision.svelte';

  const storageHint = 'Sync waves to audio. Files stay in this browser.';
  const savedHint = 'Saved in this browser. Excluded from share links.';
  const controller = new AbortController();
  const { signal } = controller;
  let input, audio;
  let paused = $state(true);
  let busy = $state(true);
  let name = $state('');
  let storage = $state(storageHint);
  let notice = $state('');
  let localTrackUrl = $state('');
  let sync = $state(true);
  let syncOnPlay = $state(false);
  let flash = $state(false);
  let tempo = $state('Ready');

  export function isSynced() {
    return !!localTrackUrl && sync && !syncOnPlay;
  }

  export function isPlaying() {
    return !paused;
  }

  export function togglePlay() {
    if (audio.paused) audio.play().catch(() => showToast('Use the track player to start playback.'));
    else audio.pause();
  }

  onMount(() => {
    const element = audio;
    restoreTrack(loadedFromHash);
    return () => {
      controller.abort();
      element.pause();
      element.removeAttribute('src');
      element.load();
      if (localTrackUrl) URL.revokeObjectURL(localTrackUrl);
      audioContext?.close();
    };
  });

  function setTrack(url, filename, waitForPlay = false) {
    audio.pause();
    // load() can cancel the queued pause event on replacement or removal.
    if (audioContext?.state === 'running') audioContext.suspend();
    if (localTrackUrl) URL.revokeObjectURL(localTrackUrl);
    localTrackUrl = url;
    syncOnPlay = waitForPlay;
    if (url) audio.src = url;
    else audio.removeAttribute('src');
    audio.load();
    name = filename;
    sync = true;
    resetBeats();
  }

  async function restoreTrack(sharedPattern) {
    try {
      const file = await accessTrackStore('readonly', store => store.get('current'));
      if (!file || signal.aborted) return;
      // Keep an incoming pattern's own clock running until the listener starts the player.
      setTrack(URL.createObjectURL(file), file.name, sharedPattern);
      storage = savedHint;
    } catch (error) {
      storage = 'Local storage unavailable. You can still play a file.';
    } finally {
      busy = false;
    }
  }

  async function chooseTrack() {
    const file = input.files[0];
    input.value = '';
    if (!file) return;
    busy = true;
    notice = '';
    try {
      // A picked File can still reference the original path. Copy the bytes locally
      // so moving or deleting the source doesn't break playback after a reload.
      const bytes = await new Response(file.stream()).blob();
      const snapshot = new File([bytes], file.name, { type: file.type });
      if (signal.aborted) return;
      const url = URL.createObjectURL(snapshot);
      if (!await canPlayTrack(url, signal) || signal.aborted) {
        URL.revokeObjectURL(url);
        notice = 'This browser can’t play that file. Try another audio format.';
        return;
      }

      setTrack(url, file.name);
      storage = 'Saving in this browser…';
      try {
        await accessTrackStore('readwrite', store => store.put(snapshot, 'current'));
        storage = savedHint;
      } catch (error) {
        storage = 'This tab only. Couldn’t update the saved track.';
      }
    } catch (error) {
      notice = 'Couldn’t read the selected file. Please choose it again.';
    } finally {
      busy = false;
    }
  }

  async function removeTrack() {
    busy = true;
    notice = '';
    setTrack('', '');
    storage = storageHint;
    try {
      await accessTrackStore('readwrite', store => store.delete('current'));
    } catch (error) {
      notice = 'Couldn’t clear browser storage. A saved track may return on reload.';
    } finally {
      busy = false;
    }
  }

  // --- Beat and treble analysis share one spectrum per frame. ---
  let audioContext, analyser, spectrum, previous;
  let binHz, trebleAmount = 0;
  const trebleLowHz = 3000, trebleHighHz = 16000;
  const impulseFraction = 0.42;
  let sampleTime = 0, lastBeat = -Infinity, period = 0, kick = 0;
  let fluxMean = 0, fluxVariance = 0;
  const intervals = [];

  async function startAnalysis() {
    try {
      // A media element can only be attached to one source. Reuse it across replacements.
      if (!audioContext) {
        audioContext = new AudioContext();
        analyser = audioContext.createAnalyser();
        analyser.fftSize = 2048;
        analyser.smoothingTimeConstant = 0;
        binHz = audioContext.sampleRate / analyser.fftSize;
        spectrum = new Float32Array(Math.min(analyser.frequencyBinCount, Math.ceil(trebleHighHz / binHz)));
        // Preserve the original 0–5 kHz range for beat detection.
        previous = new Float32Array(Math.min(spectrum.length, Math.ceil(5000 / binHz)));
        audioContext.createMediaElementSource(audio).connect(analyser).connect(audioContext.destination);
      }
      if (audioContext.state !== 'running') await audioContext.resume();
    } catch (error) {
      sync = sim.trebleWidth = false;
      notice = 'Audio analysis is unavailable in this browser.';
    }
  }

  function resetBeats() {
    trebleAmount = 0;
    sampleTime = audio.currentTime;
    lastBeat = -Infinity;
    period = 0;
    intervals.length = 0;
    kick = fluxMean = fluxVariance = 0;
    if (previous) previous.fill(0);
    flash = false;
    tempo = syncOnPlay ? 'On play' : audio.paused ? 'Ready' : 'Listening…';
  }

  function registerBeat(time) {
    const interval = time - lastBeat;
    lastBeat = time;
    kick = impulseFraction;
    if (interval > 1.1) {
      intervals.length = 0;
      period = 0;
      tempo = 'Listening…';
      return;
    }
    intervals.push(interval);
    if (intervals.length > 8) intervals.shift();
    if (intervals.length < 3) return;

    // Average intervals near the median to reject missed hits and offbeats.
    const sorted = intervals.slice().sort((a, b) => a - b);
    const median = sorted[Math.floor(sorted.length / 2)];
    const matches = intervals.filter(value => Math.abs(value - median) < median * 0.14);
    if (matches.length >= 3) {
      period = matches.reduce((sum, value) => sum + value, 0) / matches.length;
      tempo = Math.round(60 / period) + ' BPM';
    }
  }

  function trebleResponse(dt) {
    // The power-weighted center of the highs sets the width. Fade out quiet noise.
    let power = 0, weightedHz = 0;
    for (let i = Math.ceil(trebleLowHz / binHz); i < spectrum.length; i++) {
      if (spectrum[i] < -80) continue;
      const energy = 10 ** (spectrum[i] / 10);
      power += energy;
      weightedHz += i * binHz * energy;
    }
    const level = Math.max(0, Math.min(1, (10 * Math.log10(power) + 60) / 36));
    const target = power ? level * (weightedHz / power) / trebleHighHz : 0;
    // Follow sharp attacks quickly and let the lines settle more gradually.
    const tau = target > trebleAmount ? 0.035 : 0.16;
    trebleAmount += (target - trebleAmount) * (1 - Math.exp(-dt / tau));
    return trebleAmount;
  }

  $effect(() => {
    if (sim.trebleWidth && !paused) startAnalysis();
  });

  export function advance(frameDt) {
    const synced = isSynced();
    const useHighs = sim.mode === 1 && sim.trebleWidth;
    const hasSpectrum = (synced || useHighs) && !audio.paused && !audio.seeking &&
      !audio.error && audioContext?.state === 'running';
    if (hasSpectrum) analyser.getFloatFrequencyData(spectrum);

    // Only modulate the rendered width. The slider and share links keep the baseline.
    if (useHighs && hasSpectrum) {
      sim.liveWidth = sim.sharpness + (0.45 - sim.sharpness) * trebleResponse(frameDt);
    } else {
      trebleAmount = 0;
      sim.liveWidth = null;
    }

    if (!synced || audio.paused) return 0;
    const time = audio.currentTime;
    const dt = time - sampleTime;
    sampleTime = time;
    if (dt <= 0 || audio.seeking) return 0;
    if (dt > 0.25) {
      resetBeats(); // e.g. returning to a backgrounded tab
      return 0;
    }

    if (hasSpectrum) {
      // Positive spectral flux emphasizes attacks over sustained loudness.
      // Give bass transients more weight while retaining broadband percussion.
      const bassBins = 180 / binHz;
      let flux = 0;
      for (let i = 1; i < previous.length; i++) {
        const magnitude = spectrum[i] < -80 ? 0 : Math.pow(10, spectrum[i] / 40);
        flux += Math.max(0, magnitude - previous[i]) * (i < bassBins ? 1 : 0.08);
        previous[i] = magnitude;
      }
      const diff = flux - fluxMean;
      const alpha = 1 - Math.exp(-dt / 0.7);
      if (flux > 0.07 && diff > 1.6 * Math.sqrt(fluxVariance) && time - lastBeat > 0.27) {
        registerBeat(time);
      }
      fluxMean += alpha * diff;
      fluxVariance = (1 - alpha) * (fluxVariance + alpha * diff * diff);
      flash = time - lastBeat < 0.1;
    }

    // Each beat moves the wave rapidly, then coasts at the estimated tempo.
    // Both renderers consume this clock. No source parameters are modified.
    const impulse = kick * (1 - Math.exp(-dt / 0.075));
    kick -= impulse;
    const coast = (1 - impulseFraction) * dt / (period || 0.5);
    return (coast + impulse) * sim.subdivision;
  }

  function changeSync(event) {
    sync = event.currentTarget.checked;
    syncOnPlay = false;
    resetBeats();
    if (sync && !audio.paused) startAnalysis();
  }

  function onPlay() {
    syncOnPlay = false;
    if (isSynced() || audioContext) startAnalysis();
    sampleTime = audio.currentTime;
    if (!period) tempo = 'Listening…';
  }

  function onPause() {
    if (audioContext && audio.paused) audioContext.suspend();
    flash = false;
    if (audio.ended) tempo = 'Ended';
    else if (!period) tempo = 'Paused';
  }

  function onError() {
    if (!localTrackUrl) return;
    sync = false;
    notice = 'Playback failed. Choose another audio file.';
  }
</script>

<!-- Local playback is independent of the public Paired Track fields. -->
<section class="space-y-2" aria-labelledby="localTrackTitle">
  <div class="flex items-center justify-between">
    <h3 id="localTrackTitle" class="text-[11px] font-semibold uppercase tracking-wider text-slate-400">Local Track</h3>
    <input id="localTrackInput" bind:this={input} onchange={chooseTrack} type="file" accept="audio/*" hidden />
    <button id="chooseTrackBtn" disabled={busy} onclick={() => input.click()} class="flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-sky-500/15 hover:bg-sky-500/25 text-sky-300 border border-sky-500/30 text-xs font-medium transition">
      <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 10v4m4-9v14m5-17v20m5-15v10m4-7v4"/></svg>
      <span id="chooseTrackLabel">{busy ? 'Loading…' : localTrackUrl ? 'Replace' : 'Choose audio'}</span>
    </button>
  </div>
  <div id="localPlayer" class={['bg-surface-700/40 rounded-lg p-2.5 border border-slate-700/40 space-y-2', { hidden: !localTrackUrl }]}>
    <div class="flex items-center justify-between gap-2">
      <span id="localTrackName" title={name} class="truncate text-xs font-medium text-slate-100">{name}</span>
      <button id="removeTrackBtn" disabled={busy} onclick={removeTrack} title="Remove track from this browser" class="text-[11px] text-rose-400 hover:text-rose-300 px-1.5 py-0.5 rounded transition">Remove</button>
    </div>
    <audio id="localTrackAudio" bind:this={audio} bind:paused
      onplay={onPlay} onpause={onPause} onseeked={resetBeats} onerror={onError}
      controls preload="metadata" controlslist="nodownload noremoteplayback" disableremoteplayback aria-label="Local track player"></audio>
    <div class="flex items-center justify-between gap-2">
      <label class="flex items-center gap-1.5 text-xs text-slate-200 cursor-pointer">
        <input id="trackSync" onchange={changeSync} type="checkbox" checked={sync} /> Beat sync
      </label>
      <span id="trackReadout" class={['flex items-center gap-1.5 text-[11px] font-mono text-sky-300', { hidden: !sync }]}>
        <span id="trackBeatLed" class={['beat-led inline-block w-2 h-2 rounded-full bg-slate-600', { flash }]} aria-hidden="true"></span>
        <span id="trackTempo">{tempo}</span>
      </span>
      <span id="trackRateSlot">{#if isSynced()}<Subdivision />{/if}</span>
    </div>
  </div>
  <p id="trackStorage" class="text-[11px] text-slate-400" role="status">{storage}</p>
  <p id="trackNotice" class="text-[11px]" role="alert">{notice}</p>
</section>
