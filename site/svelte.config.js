import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter({ fallback: undefined }),
    paths: {
      // GitHub Pages project sites live under /<repo>; set BASE_PATH in CI.
      base: process.env.BASE_PATH ?? ''
    }
  }
};

export default config;
