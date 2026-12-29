import { sveltekit } from '@sveltejs/kit/vite'
import { defineConfig } from 'vite'
import { wuchale } from 'wuchale/vite'
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  plugins: [wuchale(), tailwindcss(), sveltekit()],
  server: {
    // The dev server only serves files in this project unless told otherwise.
    fs: { allow: ['../auto-drive-sdk-c'] },
  },
})
