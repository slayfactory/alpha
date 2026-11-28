import path from 'path';
import react from '@vitejs/plugin-react';
import autoprefixer from 'autoprefixer';
import tailwindcss from 'tailwindcss';
import {defineConfig} from 'vite';

// TK-749: пакет вкладки «Воронка» — funnel.js (IIFE: window.P42Funnel) и funnel.css; trades.js / trades.css не затрагиваются (emptyOutDir: false, сборка идёт после основной).
export default defineConfig({
  plugins: [react()],
  resolve: {alias: {'@': path.resolve(__dirname, 'src')}},
  define: {'process.env.NODE_ENV': '"production"'},
  css: {postcss: {plugins: [tailwindcss({config: './tailwind.funnel.config.js'}), autoprefixer()]}},
  build: {
    lib: {entry: 'src/funnel-main.tsx', name: 'P42FunnelLib', formats: ['iife'], fileName: () => 'funnel.js'},
    cssCodeSplit: false,
    emptyOutDir: false,
    outDir: 'dist',
    rollupOptions: {output: {assetFileNames: 'funnel[extname]'}},
  },
});
