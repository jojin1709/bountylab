import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// SvelteKit 3 reads its configuration from the plugin (no svelte.config.js).
export default defineConfig({
  plugins: [
    sveltekit({
      // SvelteKit 3 renamed $lib to #lib; keep the old alias.
      alias: { '$lib': 'src/lib' },
      adapter: adapter({
        fallback: 'index.html'
      }),
      paths: {
        // GitHub Pages project sites live under /<repo>; set BASE_PATH in CI.
        base: (process.env.BASE_PATH ?? '') as '' | `/${string}`
      }
    })
  ]
});
