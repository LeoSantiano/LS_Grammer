import { defineConfig } from 'vite';
import { resolve } from 'node:path';

// Content scripts can't be ES modules, so this one is built as a single classic script.
export default defineConfig({
  build: {
    outDir: 'dist',
    emptyOutDir: false,
    target: 'es2022',
    lib: {
      entry: resolve(import.meta.dirname, 'src/content/index.ts'),
      formats: ['iife'],
      name: 'writiqContent',
      fileName: () => 'content.js',
    },
  },
});
