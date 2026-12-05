#!/usr/bin/env node
// Throwaway Phase 0 harness: execute unmodified hydra-synth in headless
// Chromium, read RGBA8 frames, and measure capture and conversion overhead.
//
// This is an experiment outside crates/. It uses approved local dependencies
// only and does not install or download anything when run.

const { chromium } = require('playwright-core');
const fs = require('node:fs');
const path = require('node:path');

const WIDTH = Number(process.env.WIDTH ?? 320);
const HEIGHT = Number(process.env.HEIGHT ?? 180);
const FRAMES = Math.max(1, Number(process.env.FRAMES ?? 30));
const SAMPLE_WIDTH = 32;
const SAMPLE_HEIGHT = 18;

let browser;

function packageVersion(name) {
  const file = path.join(__dirname, 'node_modules', name, 'package.json');
  return JSON.parse(fs.readFileSync(file, 'utf8')).version;
}

function stats(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const percentile = (p) =>
    sorted[Math.round(((sorted.length - 1) * p) / 100)];
  return {
    mean: values.reduce((sum, value) => sum + value, 0) / values.length,
    p50: percentile(50),
    p95: percentile(95),
    max: sorted[sorted.length - 1],
  };
}

async function main() {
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
  await page.addScriptTag({
    path: path.join(
      __dirname,
      'node_modules',
      'hydra-synth',
      'dist',
      'hydra-synth.js',
    ),
  });

  const setup = await page.evaluate(
    ({ width, height }) => {
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      document.body.appendChild(canvas);
      const hydra = new window.Hydra({
        canvas,
        width,
        height,
        autoLoop: false,
        makeGlobal: false,
        detectAudio: false,
        numSources: 1,
        numOutputs: 1,
        enableStreamCapture: false,
      });
      hydra.synth.osc(4, 0.1, 1.2).out();
      const gl = canvas.getContext('webgl') || canvas.getContext('experimental-webgl');
      if (!gl) return { ok: false, reason: 'no WebGL context' };
      const debug = gl.getExtension('WEBGL_debug_renderer_info');
      window.__harness = {
        hydra,
        gl,
        sampleWidth: width < 32 ? width : 32,
        sampleHeight: height < 18 ? height : 18,
      };
      return {
        ok: true,
        renderer: debug
          ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL)
          : gl.getParameter(gl.RENDERER),
        drawingBuffer: [gl.drawingBufferWidth, gl.drawingBufferHeight],
        synthesisFunctions: typeof hydra.synth.osc === 'function',
      };
    },
    { width: WIDTH, height: HEIGHT },
  );
  if (!setup.ok) throw new Error(setup.reason);

  // Warm up shader compilation and the readback path before measuring.
  const warmupFrames = 3;
  await page.evaluate((count) => {
    const { gl, hydra } = window.__harness;
    const pixels = new Uint8Array(gl.drawingBufferWidth * gl.drawingBufferHeight * 4);
    for (let index = 0; index < count; index += 1) {
      hydra.tick(16);
      gl.readPixels(
        0,
        0,
        gl.drawingBufferWidth,
        gl.drawingBufferHeight,
        gl.RGBA,
        gl.UNSIGNED_BYTE,
        pixels,
      );
    }
  }, warmupFrames);

  const capture = [];
  const roundtrip = [];
  const conversion = [];
  const checksums = [];
  let bytesPerFrame = 0;

  for (let frame = 0; frame < FRAMES; frame += 1) {
    const started = performance.now();
    const result = await page.evaluate(() => {
      const { gl, hydra, sampleWidth, sampleHeight } = window.__harness;
      const readStarted = performance.now();
      hydra.tick(16);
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
      const captureMs = performance.now() - readStarted;

      const sample = new Uint8Array(sampleWidth * sampleHeight * 4);
      const x = Math.floor((gl.drawingBufferWidth - sampleWidth) / 2);
      const y = Math.floor((gl.drawingBufferHeight - sampleHeight) / 2);
      gl.readPixels(
        x,
        y,
        sampleWidth,
        sampleHeight,
        gl.RGBA,
        gl.UNSIGNED_BYTE,
        sample,
      );
      return {
        captureMs,
        bytes: pixels.length,
        sample: Array.from(sample),
      };
    });
    roundtrip.push(performance.now() - started);
    capture.push(result.captureMs);
    bytesPerFrame = result.bytes;

    const convertedStarted = performance.now();
    const bytes = Buffer.from(result.sample);
    let checksum = 0;
    for (const value of bytes) checksum = (checksum + value) % 4294967296;
    conversion.push(performance.now() - convertedStarted);
    checksums.push(checksum);
  }

  const hydraVersion = packageVersion('hydra-synth');
  const playwrightVersion = packageVersion('playwright-core');
  const report = {
    schema_version: 1,
    generated_at_unix_secs: Math.floor(Date.now() / 1000),
    node: process.version,
    platform: process.platform,
    arch: process.arch,
    chromium: browser.version(),
    renderer: setup.renderer,
    hydra_synth: hydraVersion,
    playwright_core: playwrightVersion,
    synthesis_functions_available: setup.synthesisFunctions,
    workload: {
      width: WIDTH,
      height: HEIGHT,
      frames: FRAMES,
      sample_width: SAMPLE_WIDTH,
      sample_height: SAMPLE_HEIGHT,
      bytes_per_frame: bytesPerFrame,
      warmup_frames: warmupFrames,
    },
    results_ms: {
      capture: stats(capture),
      evaluate_roundtrip: stats(roundtrip),
      sample_conversion: stats(conversion),
    },
    checksums: {
      first: checksums[0],
      last: checksums[checksums.length - 1],
      distinct: new Set(checksums).size,
    },
  };
  console.log(JSON.stringify(report, null, 2));
  await browser.close();
}

main().catch(async (error) => {
  console.error(error);
  if (browser) await browser.close().catch(() => {});
  process.exitCode = 1;
});
