import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { rustRenderer } from './vite.rust.js';
import tailwindcss from 'tailwindcss';

export default defineConfig({
  plugins: [
    rustRenderer(),
    svelte(),
    viteSingleFile(),
    {
      name: 'allow-local-hmr',
      apply: 'serve',
      transformIndexHtml(html) {
        return html.replace("connect-src 'none'", "connect-src 'self' ws://127.0.0.1:8080 ws://localhost:8080");
      }
    }
  ],
  server: {
    host: '127.0.0.1',
    port: 8080,
    strictPort: true,
    watch: {
      usePolling: process.env.VITE_USE_POLLING === 'true',
      ignored: ['**/target/**', '**/wasm/**']
    }
  },
  css: {
    postcss: {
      plugins: [tailwindcss({
        content: ['./index.html', './src/**/*.{svelte,js}'],
        theme: {
          extend: {
            colors: {
              surface: { 600: '#1e273a', 700: '#151b29', 800: '#0d111a', 900: '#07090e' }
            },
            fontFamily: { sans: ['Inter', 'sans-serif'], mono: ['JetBrains Mono', 'monospace'] }
          }
        }
      })]
    }
  }
});
