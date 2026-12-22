import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { resolve, join, sep } from 'node:path';

const run = promisify(execFile);
const target = resolve(process.env.CARGO_TARGET_DIR || 'renderer/target');
const platform = 'wasm32-unknown-unknown';

async function build(release, signal) {
  const args = ['build', '--manifest-path', 'renderer/Cargo.toml', '--locked', '--target', platform];
  if (release) args.push('--release');
  await run('cargo', args, { signal });
  await run('wasm-bindgen', [
    '--target', 'web', '--omit-default-module-path', '--no-typescript', '--out-dir', 'wasm',
    join(target, platform, release ? 'release' : 'debug', 'chladni.wasm')
  ], { signal });
}

export function rustRenderer() {
  return {
    name: 'rust-renderer',
    async config(_, { command }) {
      console.log('[wasm] Building renderer…');
      await build(command === 'build');
    },
    configureServer(server) {
      const src = resolve('renderer/src') + sep;
      const manifests = [resolve('renderer/Cargo.toml'), resolve('renderer/Cargo.lock')];
      const controller = new AbortController();
      let pending = false;
      let running = false;
      let timer;

      // Cargo and wasm-bindgen must finish as a pair before the browser reloads.
      async function rebuild() {
        if (running || controller.signal.aborted) return;
        pending = false;
        running = true;
        try {
          await build(false, controller.signal);
          if (!pending && !controller.signal.aborted) {
            server.moduleGraph.invalidateAll();
            server.ws.send({ type: 'full-reload' });
            server.config.logger.info('[wasm] Renderer rebuilt');
          }
        } catch (error) {
          if (!controller.signal.aborted) {
            const message = error.stderr || error.message;
            server.config.logger.error(message);
            server.ws.send({ type: 'error', err: { message, stack: '', plugin: 'rust-renderer' } });
          }
        } finally {
          running = false;
          if (pending) schedule();
        }
      }

      function schedule() {
        pending = true;
        clearTimeout(timer);
        timer = setTimeout(rebuild, 120);
      }

      function changed(event, file) {
        if (file.startsWith(src) || manifests.includes(file)) schedule();
      }
      server.watcher.on('all', changed);
      server.httpServer.once('close', () => {
        clearTimeout(timer);
        controller.abort();
        server.watcher.off('all', changed);
      });
    }
  };
}
