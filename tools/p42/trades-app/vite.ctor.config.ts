import path from 'path';
import react from '@vitejs/plugin-react';
import autoprefixer from 'autoprefixer';
import {defineConfig} from 'vite';

// TK-776b: пакет вкладки «Конструктор» — ctor.js (IIFE: window.P42Ctor) и ctor.css (свой CSS без Tailwind, ограничен корнем #ctor-root); остальные пакеты не затрагиваются (emptyOutDir: false).
export default defineConfig({
  plugins: [react()],
  resolve: {alias: {'@': path.resolve(__dirname, 'src')}},
  define: {'process.env.NODE_ENV': '"production"'},
  css: {postcss: {plugins: [autoprefixer()]}},
  build: {
    lib: {entry: 'src/ctor-main.tsx', name: 'P42CtorLib', formats: ['iife'], fileName: () => 'ctor.js'},
    cssCodeSplit: false,
    emptyOutDir: false,
    outDir: 'dist',
    rollupOptions: {output: {assetFileNames: 'ctor[extname]'}},
  },
});
