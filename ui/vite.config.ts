import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5847, strictPort: true, host: 'localhost' },
  // WebView2 is evergreen Chromium; macOS 12 ships Safari 15.
  build: { target: ['chrome111', 'safari15.4'], assetsInlineLimit: 0, rollupOptions: { input: ['index.html', 'glance.html'] } },
});
