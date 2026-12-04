#!/usr/bin/env node
// Phase 0 Hydra environment probe.
//
// Reports what is already available without installing anything, downloading
// binaries, or executing untrusted code. Missing capabilities are reported as
// unverified rather than assumed to work.

import { existsSync } from 'node:fs';
import { createRequire } from 'node:module';
import { delimiter, join } from 'node:path';

const require = createRequire(import.meta.url);

function resolvable(name) {
  try {
    return require.resolve(name);
  } catch {
    return null;
  }
}

function findExecutable(names) {
  const directories = (process.env.PATH ?? '').split(delimiter).filter(Boolean);
  for (const name of names) {
    for (const directory of directories) {
      const candidate = join(directory, name);
      if (existsSync(candidate)) return candidate;
    }
  }
  return null;
}

function appPath(candidate) {
  return existsSync(candidate) ? candidate : null;
}

const report = {
  schema_version: 1,
  node: process.version,
  platform: process.platform,
  arch: process.arch,
  environment: {
    chromium:
      findExecutable([
        'chromium',
        'chromium-browser',
        'google-chrome',
        'google-chrome-stable',
      ]) ??
      appPath('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome') ??
      appPath('/Applications/Chromium.app/Contents/MacOS/Chromium'),
    kitty: findExecutable(['kitty']),
    ghostty: findExecutable(['ghostty']),
    term_program: process.env.TERM_PROGRAM ?? null,
    tmux: process.env.TMUX ?? null,
  },
  packages: {
    hydra_synth: resolvable('hydra-synth'),
    strudel_hydra: resolvable('@strudel/hydra'),
    node_webgl: resolvable('@onirenaud/node-webgl'),
    playwright: resolvable('playwright'),
    puppeteer: resolvable('puppeteer'),
  },
  candidate_strategies: [
    {
      id: 'headless-chromium',
      status: 'unverified',
      reason: 'requires an approved browser dependency and a WebGL frame-capture harness',
    },
    {
      id: 'node-webgl',
      status: 'unverified',
      reason: 'requires an approved WebGL package and DOM shims for hydra-synth',
    },
    {
      id: 'native-js-without-webgl',
      status: 'not-pursued',
      reason: 'Hydra is a WebGL system; a non-WebGL reimplementation would be a different dialect',
    },
  ],
  blocked_by: [
    'No third-party dependency has been installed or approved in this repository.',
    'Headless WebGL, frame capture, and Hydra API compatibility have not been executed.',
  ],
};

console.log(JSON.stringify(report, null, 2));
