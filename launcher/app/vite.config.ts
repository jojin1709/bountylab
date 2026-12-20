import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

const host = process.env.TAURI_DEV_HOST;

// SvelteKit 3 reads its configuration from the plugin (no svelte.config.js).
export default defineConfig({
  plugins: [
    tailwindcss(),
    sveltekit({
      // SvelteKit 3 renamed $lib to #lib; keep the old alias.
      alias: { '$lib': 'src/lib' },
      adapter: adapter({
        fallback: 'index.html'
      })
    })
  ],
  // Tauri expects a fixed port and shows Rust errors in the terminal.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: 'ws', host, port: 1421 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] }
  }
});
