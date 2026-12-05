#!/usr/bin/env node
// Throwaway Phase 0 harness: validate Strudel initHydra() and H() against the
// current runtime in headless Chromium. No browser download; no vendoring.

const { chromium } = require('playwright-core');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');

const WIDTH = Number(process.env.WIDTH ?? 320);
const HEIGHT = Number(process.env.HEIGHT ?? 180);
const ROOT = __dirname;

let browser;
let server;

function packageVersion(name) {
  const file = path.join(ROOT, 'node_modules', name, 'package.json');
  return JSON.parse(fs.readFileSync(file, 'utf8')).version;
}

async function startServer() {
  server = http.createServer((request, response) => {
    const pathname = decodeURIComponent(
      new URL(request.url ?? '/', 'http://localhost').pathname,
    );
    const file = path.resolve(ROOT, `.${pathname === '/' ? '/index.html' : pathname}`);
    if (!file.startsWith(ROOT)) {
      response.writeHead(403).end();
      return;
    }
    fs.readFile(file, (error, data) => {
      if (error) {
        response.writeHead(404).end();
        return;
      }
      const type = file.endsWith('.html')
        ? 'text/html; charset=utf-8'
        : 'text/javascript; charset=utf-8';
      response.writeHead(200, { 'content-type': type }).end(data);
    });
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  return server.address().port;
}

async function main() {
  const port = await startServer();
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM ?? '/usr/bin/chromium',
    headless: true,
    args: [
      '--no-sandbox',
      '--enable-unsafe-swiftshader',
      '--use-gl=angle',
      '--use-angle=swiftshader',
      '--ignore-gpu-blocklist',
      '--enable-webgl',
    ],
  });
  const page = await browser.newPage({ viewport: { width: WIDTH, height: HEIGHT } });
  page.on('pageerror', (error) => console.error('page error:', error.message));
  await page.goto(`http://127.0.0.1:${port}/strudel.html`);
  await page.waitForFunction(() => Boolean(window.__strudel), null, { timeout: 30000 });

  const result = await page.evaluate(async ({ width, height }) => {
    const { initHydra, H, clearHydra, reify, getTime, setTime } =
      window.__strudel;
    setTime(() => 0);
    const initStarted = performance.now();
    const hydra = await initHydra({
      src: '/node_modules/hydra-synth/dist/hydra-synth.js',
      width,
      height,
      detectAudio: false,
      autoLoop: false,
      makeGlobal: false,
      numSources: 1,
      numOutputs: 1,
      enableStreamCapture: false,
    });
    const initMs = performance.now() - initStarted;

    const hStarted = performance.now();
    const hValue = H(reify(0.42))();
    const hMs = performance.now() - hStarted;

    if (!hydra || typeof hydra.synth?.osc !== 'function') {
      throw new Error('initHydra did not expose Hydra synthesis functions');
    }
    hydra.synth.osc(4, 0.1, 1.2).out();
    hydra.tick(16);

    const canvas = document.getElementById('hydra-canvas');
    const gl = canvas.getContext('webgl');
    const pixels = new Uint8Array(
      gl.drawingBufferWidth * gl.drawingBufferHeight * 4,
    );
    gl.readPixels(
      0,
      0,
      gl.drawingBufferWidth,
      gl.drawingBufferHeight,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      pixels,
    );
    let checksum = 0;
    for (const value of pixels) checksum = (checksum + value) % 4294967296;

    clearHydra();
    return {
      initMs,
      hMs,
      hValue,
      clock: getTime(),
      oscFunction: typeof hydra.synth.osc,
      drawingBuffer: [gl.drawingBufferWidth, gl.drawingBufferHeight],
      bytes: pixels.length,
      checksum,
      canvasRemoved: !document.getElementById('hydra-canvas'),
    };
  }, { width: WIDTH, height: HEIGHT });

  const report = {
    schema_version: 1,
    generated_at_unix_secs: Math.floor(Date.now() / 1000),
    node: process.version,
    platform: process.platform,
    arch: process.arch,
    chromium: browser.version(),
    packages: {
      hydra_synth: packageVersion('hydra-synth'),
      playwright_core: packageVersion('playwright-core'),
      strudel_hydra: packageVersion('@strudel/hydra'),
      strudel_core: packageVersion('@strudel/core'),
      strudel_draw: packageVersion('@strudel/draw'),
      strudel_pattern: packageVersion('@strudel/pattern'),
    },
    workload: { width: WIDTH, height: HEIGHT },
    validation: {
      init_hydra_ms: result.initMs,
      hydra_functions_available: result.oscFunction === 'function',
      h_return_value: result.hValue,
      h_call_ms: result.hMs,
      strudel_clock: result.clock,
      frame: {
        drawing_buffer: result.drawingBuffer,
        bytes: result.bytes,
        checksum: result.checksum,
      },
      clear_hydra_removed_canvas: result.canvasRemoved,
      passed:
        result.oscFunction === 'function' &&
        result.hValue === 0.42 &&
        result.bytes === WIDTH * HEIGHT * 4 &&
        result.canvasRemoved,
    },
  };
  console.log(JSON.stringify(report, null, 2));
}

main()
  .catch((error) => {
    console.error(error);
    process.exitCode = 1;
  })
  .finally(async () => {
    if (browser) await browser.close().catch(() => {});
    if (server) await new Promise((resolve) => server.close(resolve));
  });
