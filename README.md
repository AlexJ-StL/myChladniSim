# Chladni Lab — 2D Chladni & Wave Interference Simulator

An interactive, GPU-accelerated browser app for exploring **Chladni patterns**, **2D wave interference**, and **acoustic superposition** in real time.

> **Run it right in your browser — either download the single HTML file *OR* open it directly from the GitHub Pages site (https://alexj-stl.github.io/myChladniSim/)**
>	*No installation, no servers, no build steps*

---

## Quick Start

### Instant visit (nothing to download)

* Simply navigate to **https://alexj-stl.github.io/myChladniSim/** and have fun!

### Prefer a local copy?

*The Download Method*

Whether you're on **Windows**, **Mac**, or **Linux**, you just need to download one file (`index.html`) and open it in a modern browser (Chrome, Firefox, Safari, Edge, or Brave).

#### Option A: The Easy Way (No Tech Skills Required)

1. On this GitHub page (`https://github.com/AlexJ-StL/myChladniSim`), click on **`index.html`**.

2. Click the **Download raw file** button (the small down-arrow icon on the right side of the file view).

3. Find `index.html` in your **Downloads** folder and open it:

   * **Windows:** Double-click the file. If it asks which app to use, choose **Microsoft Edge**, **Chrome**, or **Firefox**.

   * **Mac:** Double-click the file (opens in Safari/Chrome), or right-click → **Open With** → pick your browser.

   * **Linux:** Double-click the file, or open your browser and drag `index.html` directly into an empty tab.

#### Option B: The Less Easy, But Still Pretty Easy Way (Clone & Open in Terminal)

```bash
git clone https://github.com/AlexJ-StL/myChladniSim.git
cd myChladniSim

# Open directly from the terminal
open index.html        # macOS
xdg-open index.html    # Linux
start index.html       # Windows (Command Prompt)
```

---

## Local Development

Run `make dev` from the repo root and open [http://127.0.0.1:8080/](http://127.0.0.1:8080/).
Refresh after editing `index.html`. Press Ctrl+C in the same terminal to stop and remove the container.

For detached mode, run `docker compose up -d`. Stop it with `docker compose down`.

Alternatively, run `python3 -m http.server 8000 --bind 127.0.0.1` and open [http://127.0.0.1:8000/](http://127.0.0.1:8000/).

## What It Does

A traditional Chladni plate uses sand and a single vibrating frequency to reveal **nodal lines**—quiet areas where the plate stands still. This simulator lets you go further by placing **up to 16 independent wave sources** on a 2D plane and watching their waves overlap in real time.

* **Draggable Focal Points:** Click and drag numbered pins directly on the `(X, Y)` canvas.

* **Double-Click to Add:** Double-click anywhere on the canvas to drop a new wave source.

* **3 Visualization Modes:**

  * **Nodal Map (Chladni Sand):** Highlights zero-movement lines where $\vert{}Z\vert{} \approx 0$. Adjust *Sand Line Width* to sharpen or soften the lines.

  * **Wave Field:** Shows signed peaks and troughs ($\pm Z$), similar to ripples interacting on a pond.

  * **Interference Energy:** Displays absolute vibration intensity ($\vert{}Z\vert{}$).

* **8 Color Palettes:** Classic Chladni (Obsidian/Gold), Viridis, Plasma, Inferno, Magma, Electric Cyan, Neon Sunset, and Monochrome.

* **Quick Presets:** Jump straight into *Dipole*, *Quad Triangle*, *4-Corner Sq*, or *Harmonic Beat*.

* **Local Track** — Play audio from your device and let detected beats drive the waves. The file stays in your browser.

* **BPM Sync & Tap Tempo:** Lock the animation speed to the music you're listening to (**60–200 BPM**), use **Tap Tempo**, choose beat subdivisions (`1/4×` to `4×`), or toggle **BPM: OFF** for free-running speed.

* **Paired Track (optional):** Enter the *Artist — Song Title* & *Streaming Service URL* that inspired your creation.

* **Shareable Pattern Links:** Click **Share Pattern** to encode your exact pin positions, frequencies, amplitudes, phases, palette, mode, BPM/free speed, and optional paired track into the URL (`#p=...`) and copy it to your clipboard.

* **Live Wave Equation:** Displays the superposition formula at the bottom of the control panel and updates every term live as you drag pins or tweak sliders.

---

## Play a local track

1. Under **Local Track**, click **Choose audio** and select a file your browser can play.
2. Press **Play**. With **Beat sync** checked, the blue light flashes on detected beats and each beat speeds up the waves briefly. The BPM estimate appears after several regular beats.
3. Use the player to seek, pause or adjust volume. The multiplier changes wave speed without changing playback speed. Uncheck **Beat sync** to use manual tempo or free speed while listening.

**Replace** swaps the track. **Remove** clears the saved copy. The browser remembers one track in IndexedDB and restores it paused on reload. If storage is blocked or full, you can still play the file in the current tab. Different site addresses and ports have separate storage.

**Share Pattern** excludes the local file and filename. Only the optional **Paired Track** fields share a title or URL. Opening a shared pattern keeps its own tempo until you play your local track.

## Controls & Shortcuts

| Action | How | 
| ----- | ----- | 
| Move a wave source | Drag its numbered pin on the canvas | 
| Add a new source | Double-click the canvas or click **Add Point** | 
| Play / Pause | Press **`Space`** or click the Play/Pause button | 
| Hide / Show pins | Click **Pins** in the bottom-left bar | 
| Collapse controls | Click the `»` button at the top-right of the sidebar | 
| Share a pattern | Click **Share Pattern** in the top-left bar |
| Set the tempo | Drag the BPM slider, type a BPM value, or click **Tap Tempo** repeatedly | 

---

## The Physics & Math

Every pixel $(x, y)$ on the screen calculates the normalized **superposition** of all active wave sources at time $t$:

$$
Z(x, y, t) = \frac{1}{\sum_{i=1}^{n} A_i} \sum_{i=1}^{n} A_i \cdot \sin\left(k_i \cdot d_i - \omega_i t + \phi_i\right)
$$

Where:

* $d_i = \sqrt{(x - x_i)^2 + (y - y_i)^2}$ is the aspect-ratio-corrected distance from pixel $(x, y)$ to source $i$.

* $A_i$ is the **amplitude** (strength) of source $i$.

* $k_i$ is the **wave number / frequency** controlling ring density.

* $\phi_i$ is the **phase offset** in radians.

* $\omega_i$ is the angular velocity (scaled slightly with $k_i$ for dispersion feel).

In **Nodal Map** mode, sand accumulation is approximated with a Gaussian curve centered at $Z = 0$, lighting up the exact points where overlapping waves cancel each other out.

---

## Technical Overview (For Developers)

* **Single-File Architecture:** Pure HTML/CSS/JS in one file — no backend, bundler, or runtime dependencies (Tailwind utilities are pre-compiled and inlined).

* **GPU Rendering:** Uses a custom **WebGL GLSL fragment shader** to evaluate up to 16 wave sources per pixel in parallel at 60 FPS with zero per-frame garbage collection (reusable `Float32Array` uniform buffers).

* **Graceful Fallback:** Automatically falls back to an **HTML5 Canvas 2D** pixel buffer if WebGL is unavailable (with a simplified grayscale approximation of the palettes).

* **Beat detection** — A Web Audio analyser tracks sudden increases in spectral energy during playback, with extra weight on bass. Recent beat intervals set the wave speed in both renderers. The estimate works best with a steady pulse.

* **State Serialization:** Share links serialize the active configuration to URL-safe Base64 inside the URL hash (`#p=...`).

* **Styling:** Tailwind CSS utility classes, pre-compiled ahead of time and inlined into this single file — no CDN and no web fonts, so it works fully offline (the UI uses `Inter`/`JetBrains Mono` if installed, otherwise system font fallbacks). If you add new utility classes, regenerate that `<style>` block with the Tailwind v3 CLI (`npx tailwindcss@3 -i input.css -o utilities.css --minify`, where `input.css` contains the `@tailwind` directives and the config sets `darkMode: 'class'`, the `surface` palette, and the Inter/JetBrains Mono font stacks) and replace the generated block in `index.html`.

### Browser Compatibility

Works on any modern desktop or mobile browser supporting WebGL (or Canvas 2D fallback):

* Chrome / Chromium / Brave / Edge

* Firefox

* Safari (macOS & iOS)

---

## License

MIT — see the [LICENSE](LICENSE) file.
