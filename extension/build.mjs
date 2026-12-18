import { build } from 'vite';
import { copyFileSync, cpSync, existsSync, mkdirSync, rmSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const distDir = resolve(__dirname, 'dist');

async function main() {
  if (existsSync(distDir)) {
    rmSync(distDir, { recursive: true, force: true });
  }
  mkdirSync(distDir, { recursive: true });

  // 1. Build Popup (HTML + TS + CSS)
  await build({
    root: resolve(__dirname, 'src/popup'),
    base: './',
    build: {
      outDir: resolve(distDir, 'popup'),
      emptyOutDir: true,
      rollupOptions: {
        input: resolve(__dirname, 'src/popup/index.html'),
      },
    },
    logLevel: 'warn',
  });

  // 2. Build Background Service Worker (ES module)
  await build({
    configFile: false,
    build: {
      outDir: distDir,
      emptyOutDir: false,
      lib: {
        entry: resolve(__dirname, 'src/background/service-worker.ts'),
        formats: ['es'],
        fileName: () => 'background.js',
      },
      rollupOptions: {
        output: {
          inlineDynamicImports: true,
        },
      },
    },
    logLevel: 'warn',
  });

  // 3. Build Content Script (self-contained IIFE for Chrome MV3 content_scripts)
  await build({
    configFile: false,
    build: {
      outDir: distDir,
      emptyOutDir: false,
      lib: {
        entry: resolve(__dirname, 'src/content/index.ts'),
        name: 'VietCheckContent',
        formats: ['iife'],
        fileName: () => 'content.js',
      },
      rollupOptions: {
        output: {
          inlineDynamicImports: true,
        },
      },
    },
    logLevel: 'warn',
  });

  // 4. Copy manifest.json, icons, and compiled WASM binary
  copyFileSync(
    resolve(__dirname, 'public/manifest.json'),
    resolve(distDir, 'manifest.json')
  );

  const iconsSrc = resolve(__dirname, 'public/icons');
  if (existsSync(iconsSrc)) {
    cpSync(iconsSrc, resolve(distDir, 'icons'), { recursive: true });
  }

  const wasmOutDir = resolve(distDir, 'wasm');
  mkdirSync(wasmOutDir, { recursive: true });
  copyFileSync(
    resolve(__dirname, 'src/wasm/vietcheck_core_bg.wasm'),
    resolve(wasmOutDir, 'vietcheck_core_bg.wasm')
  );

  console.log('✅ VietCheck Chrome Extension built to:', distDir);
}

main().catch((err) => {
  console.error('❌ Build failed:', err);
  process.exit(1);
});
