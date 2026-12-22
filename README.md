# Chladni Lab — 2D and 3D Wave Interference Simulator

An interactive, GPU-accelerated browser app for exploring **Chladni patterns**, **2D wave interference**, and **acoustic superposition** in real time.

## Quick Start

Open [Chladni Lab on GitHub Pages](https://alexj-stl.github.io/myChladniSim/) or build a standalone copy below.

## Local Development

With Docker Compose running, start the Vite server from the repo root.

```sh
make dev
```

Open [http://127.0.0.1:8080/](http://127.0.0.1:8080/) when Vite is ready. The first run builds a Rust and Node image. Docker keeps the Cargo build cache across restarts.

- Svelte and CSS edits hot reload. Editing the player itself can reset playback.
- Rust and GLSL edits in `renderer/src/` trigger a WASM rebuild and a page refresh. If compilation fails, fix the error and save again. The previous module stays loaded.
- Press Ctrl+C to stop and remove the container. For detached mode, use `docker compose up -d --build` and `docker compose down`.

### Build cleanup

Run `make clean-preview` to preview stale Cargo files. Run `make clean` to remove artifacts older than seven days from this project's Docker target volume. Both commands use `cargo-sweep`.

### Running without Docker

Use Node.js 24 and Rust 1.92 with the WASM target. The `wasm-bindgen` CLI version must match `renderer/Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
npm ci
npm run dev
```

For local build cleanup, install `cargo-sweep` and preview with `cargo sweep --dry-run --time 7 renderer`. Omit `--dry-run` to prune.

## Standalone HTML

After the local setup, run `npm run build` and open `dist/index.html` directly in a browser. The single file includes the WASM, styles and shaders. For static hosting, publish `dist/`. The root `index.html` is Vite's source entry point.

## What It Does

A traditional Chladni plate uses sand and a single vibrating frequency to reveal **nodal lines**—quiet areas where the plate stands still. This simulator lets you go further by placing **up to 16 independent wave sources** on a 2D plane and watching their waves overlap in real time.

* **3D surface** — Click **3D** in the bottom toolbar to see wave displacement as height. Drag to orbit, scroll to zoom and double-click to reset the camera. Edit sources in the sidebar or toggle back to 2D to drag pins. Share links remember the view and open at the default camera angle.

* **Draggable Focal Points:** Click and drag numbered pins directly on the `(X, Y)` canvas.

* **Double-Click to Add:** Double-click anywhere on the 2D canvas to drop a new wave source.

* **3 Visualization Modes:**

  * **Nodal Map (Chladni Sand):** Highlights zero-movement lines where $\vert{}Z\vert{} \approx 0$. Adjust *Sand Line Width* to sharpen or soften the lines.

  * **Wave Field:** Shows signed peaks and troughs ($\pm Z$), similar to ripples interacting on a pond.

  * **Interference Energy:** Displays absolute vibration intensity ($\vert{}Z\vert{}$).

* **8 Color Palettes:** Classic Chladni (Obsidian/Gold), Viridis, Plasma, Inferno, Magma, Electric Cyan, Neon Sunset, and Monochrome.

* **Effects** — Open the **Effects** tab beside **Wave Controls** and click an effect to add it. Stack up to eight effects, including repeats. They run from top to bottom in both views. Use the arrows to reorder, uncheck a stage to bypass it, or adjust **Mix** to blend it with its input. Use **Bypass all** to compare with the original. **Share Pattern** saves the chain and its settings.

  * **Luminance Echo** leaves trails behind bright areas. Set the brightness threshold, decay time and delay between afterimages. Zero delay samples every frame.
  * **Pixelate** groups pixels into square blocks.
  * **Color Halftone** draws red, green and blue dot grids with adjustable spacing and angle.
  * **Kaleidoscope** mirrors a wedge around the center. Adjust the number of segments, rotation and zoom.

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
4. In **Nodal Map**, check **Highs control width** under **Sand Line Width** to thicken the lines as the treble shifts higher (3–16 kHz). The slider sets the baseline. Pausing or unchecking restores that width. This works with **Beat sync** on or off.

**Replace** swaps the track. **Remove** clears the saved copy. The browser remembers one track in IndexedDB and restores it paused on reload. If storage is blocked or full, you can still play the file in the current tab. Different site addresses and ports have separate storage.

**Share Pattern** excludes the local file and filename. Only the optional **Paired Track** fields share a title or URL. Opening a shared pattern keeps its own tempo until you play your local track.

## Controls & Shortcuts

| Action | How | 
| ----- | ----- | 
| Move a wave source | Drag its numbered pin on the canvas | 
| Add a new source | Double-click the 2D canvas or click **Add Point** |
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

* **App** — Svelte 5 components share simulation settings in `src/simulation.svelte.js`. Vite bundles the app into one offline HTML file. Audio processing and storage stay in the browser.

* **Renderer** — `renderer/src/lib.rs` owns the animation clock and scene. Svelte sends source data when it changes, plus elapsed simulation time, line width and the view flag per frame. The HTML controls and Web Audio player remain in the browser.

* **WebGL** — Rust owns buffers, uniforms and draw calls in `renderer/src/gl.rs`. The GLSL in `renderer/src/shaders/` ships inside WASM. The 2D fragment shader and 3D vertex shader share the wave equation. `surface.rs` builds the mesh and camera transforms.

* **Canvas fallback** — Without WebGL, Rust renders a lower-resolution 2D pixel buffer using simplified palettes. The 3D toggle requires WebGL.

* **Beat detection** — A Web Audio analyser tracks sudden increases in spectral energy during playback, with extra weight on bass. Recent beat intervals set the wave speed in both renderers. The estimate works best with a steady pulse.

* **State Serialization:** Share links serialize the active configuration to URL-safe Base64 inside the URL hash (`#p=...`).

* **Styling** — Vite compiles Tailwind CSS v3 from the classes in `src/`. Custom styles live in `src/app.css` and the theme is in `vite.config.js`. The UI uses locally installed Inter and JetBrains Mono when available.

### Browser Compatibility

The app requires WebAssembly and either WebGL or Canvas 2D. Modern browsers include the following.

* Chrome / Chromium / Brave / Edge

* Firefox

* Safari (macOS & iOS)

---

## License

MIT — see the [LICENSE](LICENSE) file.
