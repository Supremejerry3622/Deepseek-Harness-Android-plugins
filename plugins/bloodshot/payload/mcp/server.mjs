#!/usr/bin/env node
// Bloodshot MCP server — stdio JSON-RPC bridge for anomalyco/bloodshot.
//
// Exposes the Bloodshot agent CLI (catalog, list, probe, verify, render, stills,
// qa) plus the bundled official skill references and examples. The standalone
// Bloodshot CLI ships for macOS arm64 and Linux x86_64 only, so on platforms
// without a runnable binary the reference/example tools still work offline and
// the CLI tools explain how to point at a checkout or binary.

import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const PAYLOAD_DIR = path.resolve(HERE, '..');
const SKILL_DIR = path.join(PAYLOAD_DIR, 'skills', 'bloodshot');
const DOCS_DIR = path.join(PAYLOAD_DIR, 'docs');

const SERVER_NAME = 'bloodshot';
const SERVER_VERSION = '1.0.0';
const DEFAULT_PROTOCOL_VERSION = '2025-06-18';

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

function textResult(text, isError = false) {
  return { content: [{ type: 'text', text: String(text) }], isError };
}

function jsonResult(value, isError = false) {
  return textResult(JSON.stringify(value, null, 2), isError);
}

function expandHome(p) {
  if (!p) return p;
  if (p === '~') return os.homedir();
  if (p.startsWith('~/')) return path.join(os.homedir(), p.slice(2));
  return p;
}

function exists(p) {
  try {
    fs.accessSync(p, fs.constants.F_OK);
    return true;
  } catch {
    return false;
  }
}

function isExecutable(p) {
  try {
    fs.accessSync(p, fs.constants.X_OK);
    return fs.statSync(p).isFile();
  } catch {
    return false;
  }
}

function which(name) {
  const dirs = (process.env.PATH || '').split(path.delimiter).filter(Boolean);
  for (const dir of dirs) {
    const cand = path.join(dir, name);
    if (isExecutable(cand)) return cand;
  }
  return null;
}

function tail(text, limit = 20000) {
  if (text.length <= limit) return text;
  return `…(${text.length - limit} earlier characters trimmed)…\n` + text.slice(-limit);
}

// ---------------------------------------------------------------------------
// Project / binary resolution
// ---------------------------------------------------------------------------

function findProjectRoot(hint) {
  const starts = [];
  if (hint) starts.push(expandHome(hint));
  if (process.env.BLOODSHOT_PROJECT) starts.push(expandHome(process.env.BLOODSHOT_PROJECT));
  starts.push(process.cwd());

  for (const start of starts) {
    let dir = path.resolve(start);
    for (let i = 0; i < 8; i++) {
      if (
        exists(path.join(dir, 'scripts', 'bloodshot')) ||
        exists(path.join(dir, 'workspace.blood')) ||
        exists(path.join(dir, 'src', 'cli', 'bloodshot.blood'))
      ) {
        return dir;
      }
      const parent = path.dirname(dir);
      if (parent === dir) break;
      dir = parent;
    }
  }
  return null;
}

function resolveCli(projectHint) {
  const project = findProjectRoot(projectHint);
  const envBin = process.env.BLOODSHOT_BIN ? expandHome(process.env.BLOODSHOT_BIN) : null;

  // 1. Explicit BLOODSHOT_BIN (binary or launcher script).
  if (envBin && exists(envBin)) {
    return { kind: 'bin', path: envBin, project, source: 'BLOODSHOT_BIN' };
  }

  // 2. On-device Android runtime launcher (isolated glibc + Blood compiler).
  const prefixBin = path.join(process.env.PREFIX || path.join(os.homedir(), 'usr'), 'bin');
  const runtimeCli = path.join(prefixBin, 'bloodshot-cli');
  if (isExecutable(runtimeCli)) {
    return { kind: 'bin', path: runtimeCli, project, source: 'android-runtime' };
  }

  // 3. Standalone binary on PATH.
  const onPath = which('bloodshot');
  if (onPath) return { kind: 'bin', path: onPath, project, source: 'PATH' };

  // 4. Standard standalone install locations.
  const homeCandidates = [
    path.join(os.homedir(), '.local', 'bin', 'bloodshot'),
    path.join(prefixBin, 'bloodshot'),
  ];
  for (const cand of homeCandidates) {
    if (isExecutable(cand)) return { kind: 'bin', path: cand, project, source: 'home' };
  }

  // 5. Source checkout launcher.
  if (project) {
    const launcher = path.join(project, 'scripts', 'bloodshot');
    if (exists(launcher)) return { kind: 'launcher', path: launcher, project, source: 'checkout' };
  }

  return { kind: null, path: null, project, source: null };
}

function platformInfo() {
  const platform = process.platform;
  const arch = process.arch;
  let standalone = null;
  if (platform === 'darwin' && arch === 'arm64') standalone = 'macos-arm64';
  else if (platform === 'linux' && arch === 'x64') standalone = 'linux-x64';
  else if (platform === 'android' && arch === 'arm64') standalone = 'android-arm64-ondevice';
  const note =
    (platform === 'linux' || platform === 'android') && arch === 'arm64'
      ? 'Android/Linux arm64 has no published standalone build; use the on-device bloodshot-cli runtime launcher (isolated glibc + Blood compiler), or a Linux x86_64/macOS arm64 host.'
      : standalone
        ? 'A signed standalone Bloodshot CLI is published for this platform.'
        : 'No published standalone Bloodshot CLI for this platform; build from source or point BLOODSHOT_BIN at a binary.';
  return { platform, arch, standalone, note };
}

function runProcess(command, args, options = {}) {
  const { cwd, timeoutMs = 120000, env } = options;
  return new Promise((resolve) => {
    let stdout = '';
    let stderr = '';
    let timedOut = false;
    let settled = false;

    let child;
    try {
      child = spawn(command, args, {
        cwd,
        env: { ...process.env, ...(env || {}) },
        stdio: ['ignore', 'pipe', 'pipe'],
      });
    } catch (error) {
      resolve({ code: null, stdout: '', stderr: String(error?.message || error), timedOut: false, spawnError: true });
      return;
    }

    const timer = setTimeout(() => {
      timedOut = true;
      try {
        child.kill('SIGTERM');
      } catch {}
      setTimeout(() => {
        try {
          child.kill('SIGKILL');
        } catch {}
      }, 3000).unref?.();
    }, timeoutMs);

    child.stdout.on('data', (chunk) => {
      stdout += chunk.toString();
    });
    child.stderr.on('data', (chunk) => {
      stderr += chunk.toString();
    });
    child.on('error', (error) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      resolve({ code: null, stdout, stderr: stderr + String(error?.message || error), timedOut, spawnError: true });
    });
    child.on('close', (code) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      resolve({ code, stdout, stderr, timedOut });
    });
  });
}

async function runCli(cli, args, options = {}) {
  const { project, timeoutMs = 180000, env } = options;
  if (!cli || !cli.path) {
    return {
      ok: false,
      code: null,
      stdout: '',
      stderr:
        'No Bloodshot CLI found. Install the standalone CLI (macOS arm64 / Linux x86_64), point BLOODSHOT_BIN at a binary, or pass a project checkout containing scripts/bloodshot.',
      command: null,
    };
  }

  let command = cli.path;
  let argv = args;

  if (cli.kind === 'launcher') {
    // scripts/bloodshot is a bash script that needs the checkout root as cwd.
    command = 'bash';
    argv = [cli.path, ...args];
  }

  const cwd = project || (cli.project ? cli.project : undefined);
  const result = await runProcess(command, argv, { cwd, timeoutMs, env });
  return {
    ok: result.code === 0 && !result.timedOut,
    code: result.code,
    timedOut: result.timedOut,
    stdout: tail(result.stdout),
    stderr: tail(result.stderr),
    command: [cli.path, ...args].join(' '),
  };
}

function formatRun(result) {
  const lines = [];
  if (result.command) lines.push(`$ ${result.command}`);
  if (result.timedOut) lines.push('(timed out)');
  if (result.stdout) lines.push(result.stdout.trimEnd());
  if (result.stderr) {
    lines.push(result.stdout ? '\n--- stderr ---\n' + result.stderr.trimEnd() : result.stderr.trimEnd());
  }
  if (!result.stdout && !result.stderr) lines.push(`(no output, exit code ${result.code})`);
  return lines.join('\n');
}

// ---------------------------------------------------------------------------
// Bundled reference material
// ---------------------------------------------------------------------------

function listFilesRecursive(root, base = root, out = []) {
  if (!exists(root)) return out;
  for (const entry of fs.readdirSync(root, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const full = path.join(root, entry.name);
    if (entry.isDirectory()) listFilesRecursive(full, base, out);
    else out.push(path.relative(base, full).split(path.sep).join('/'));
  }
  return out;
}

function safeResolveWithin(root, rel) {
  const resolved = path.resolve(root, rel);
  const rootResolved = path.resolve(root);
  if (resolved !== rootResolved && !resolved.startsWith(rootResolved + path.sep)) return null;
  return resolved;
}

function referenceRoot(kind) {
  switch (kind) {
    case 'example':
      return path.join(SKILL_DIR, 'examples');
    case 'script':
      return path.join(SKILL_DIR, 'scripts');
    case 'doc':
      return DOCS_DIR;
    case 'reference':
    default:
      return path.join(SKILL_DIR, 'references');
  }
}

// ---------------------------------------------------------------------------
// Tool definitions
// ---------------------------------------------------------------------------

const TOOLS = [
  {
    name: 'bloodshot_status',
    description:
      'Report Bloodshot plugin status: detected CLI (standalone binary or checkout launcher), project root, platform, bundled skill/reference counts, and where to get a binary.',
    inputSchema: {
      type: 'object',
      properties: {
        project: { type: 'string', description: 'Optional path to a Bloodshot project checkout.' },
      },
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_catalog',
    description:
      'Search the Bloodshot API catalog by phrase or type name (e.g. "Scene3D.diffuser", "sdf_mesh") and return signatures and source locations. Runs `bloodshot catalog <query>`.',
    inputSchema: {
      type: 'object',
      properties: {
        query: { type: 'string', description: 'Phrase or type name to search for.' },
        limit: { type: 'number', description: 'Maximum matches (default 5).' },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      required: ['query'],
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_list',
    description:
      'List runnable Bloodshot films in a project checkout (`bloodshot list [folder] --names`).',
    inputSchema: {
      type: 'object',
      properties: {
        folder: { type: 'string', description: 'Optional film folder/group filter.' },
        names: { type: 'boolean', description: 'Print names only (default true).' },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_probe',
    description:
      'Dump live Bloodshot engine limits and environment variables as JSON (`bloodshot probe --json`).',
    inputSchema: {
      type: 'object',
      properties: {
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_verify',
    description:
      'Build (as needed) and verify a Bloodshot film on the CPU (`bloodshot verify <film> [--json]`). Expects CLEAN when the film is defect-free.',
    inputSchema: {
      type: 'object',
      properties: {
        film: { type: 'string', description: 'Film name (e.g. copper_relay, celadon).' },
        json: { type: 'boolean', description: 'Ask for JSON output.' },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      required: ['film'],
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_render',
    description:
      'Render a Bloodshot film to a movie file (`bloodshot render <film> [out.mp4]`). Supports from/to frame ranges and extra flags.',
    inputSchema: {
      type: 'object',
      properties: {
        film: { type: 'string', description: 'Film name (e.g. copper_relay, celadon).' },
        output: { type: 'string', description: 'Output movie path (default target/<film>.mp4).' },
        from: { type: 'string', description: 'Optional start frame/time (e.g. f60).' },
        to: { type: 'string', description: 'Optional end frame/time (e.g. f120).' },
        extraArgs: {
          type: 'array',
          items: { type: 'string' },
          description: 'Additional flags passed through to the renderer.',
        },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      required: ['film'],
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_still',
    description:
      'Render still frames from a built Bloodshot film. Runs the built film binary with --stills <outDir> --at <frames>; builds first with verify if the binary is missing.',
    inputSchema: {
      type: 'object',
      properties: {
        film: { type: 'string', description: 'Film name (e.g. copper_relay, celadon).' },
        at: { type: 'string', description: 'Frames to render, e.g. "f0,f57,f119" (required).' },
        outDir: { type: 'string', description: 'Output directory for stills (default target/<film>-stills).' },
        set: {
          type: 'array',
          items: { type: 'string' },
          description: 'Parameter overrides as NAME=VALUE (passed as --set NAME=VALUE).',
        },
        extraArgs: {
          type: 'array',
          items: { type: 'string' },
          description: 'Additional flags passed through to the film binary.',
        },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      required: ['film', 'at'],
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_qa',
    description:
      'Run Bloodshot QA on a rendered movie or audio/frames (`bloodshot qa ... [--json]`).',
    inputSchema: {
      type: 'object',
      properties: {
        args: {
          type: 'array',
          items: { type: 'string' },
          description: 'Arguments after `qa` (e.g. ["--frames","target/relay-qa","--fps","60"]).',
        },
        json: { type: 'boolean', description: 'Ask for JSON output.' },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_run',
    description:
      'Run any other Bloodshot CLI subcommand through the checkout launcher (`bloodshot <subcommand> [args]`), e.g. setup, check, build, sheet, image, measure, frames.',
    inputSchema: {
      type: 'object',
      properties: {
        subcommand: { type: 'string', description: 'Bloodshot subcommand (e.g. setup, check, build, sheet).' },
        args: {
          type: 'array',
          items: { type: 'string' },
          description: 'Arguments after the subcommand.',
        },
        timeoutMs: { type: 'number', description: 'Timeout in milliseconds (default 180000).' },
        project: { type: 'string', description: 'Optional Bloodshot project checkout path.' },
      },
      required: ['subcommand'],
      additionalProperties: false,
    },
  },
  {
    name: 'bloodshot_reference',
    description:
      'Read bundled official Bloodshot documentation offline: list or read references (camera, lighting, materials, rendering, qa, …), examples (.blood films), docs, or scripts. No CLI required.',
    inputSchema: {
      type: 'object',
      properties: {
        kind: {
          type: 'string',
          enum: ['reference', 'example', 'doc', 'script', 'all'],
          description: 'Which bundled section to list/read (default "all" when no name is given, otherwise "reference").',
        },
        name: {
          type: 'string',
          description: 'File name or relative path within the section, e.g. "camera.md" or "examples/copper_relay.blood". Omit to list files.',
        },
      },
      additionalProperties: false,
    },
  },
];

// ---------------------------------------------------------------------------
// Tool handlers
// ---------------------------------------------------------------------------

function filmBinaryPath(project, film) {
  if (!project) return null;
  const suffix = process.platform === 'win32' ? '.exe' : '';
  const cand = path.join(project, 'target', film + suffix);
  return isExecutable(cand) ? cand : null;
}

async function callTool(name, args = {}) {
  const projectHint = args.project;
  const cli = resolveCli(projectHint);
  const project = cli.project || findProjectRoot(projectHint);

  switch (name) {
    case 'bloodshot_status': {
      const plat = platformInfo();
      const references = listFilesRecursive(path.join(SKILL_DIR, 'references'));
      const examples = listFilesRecursive(path.join(SKILL_DIR, 'examples'));
      const docs = listFilesRecursive(DOCS_DIR);
      return jsonResult({
        server: SERVER_NAME,
        version: SERVER_VERSION,
        platform: plat,
        cli: {
          found: Boolean(cli.path),
          kind: cli.kind,
          path: cli.path,
          source: cli.source,
        },
        projectRoot: project,
        bundled: {
          skill: exists(path.join(SKILL_DIR, 'SKILL.md')),
          references: references.length,
          examples: examples.length,
          docs: docs.length,
          payloadDir: PAYLOAD_DIR,
        },
        nextStep: cli.path
          ? 'CLI detected. Use bloodshot_list, bloodshot_catalog, bloodshot_verify, bloodshot_render, bloodshot_still, bloodshot_qa.'
          : 'No CLI detected. Read bundled docs with bloodshot_reference; on Android ARM64 install the standalone CLI on a Linux x86_64/macOS arm64 host or build from source, then set BLOODSHOT_BIN or pass project=.',
      });
    }

    case 'bloodshot_catalog': {
      const limit = Number.isFinite(args.limit) ? Math.max(1, Math.floor(args.limit)) : 5;
      const result = await runCli(cli, ['catalog', String(args.query), '--limit', String(limit), '--json'], { project });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_list': {
      const argv = ['list'];
      if (args.folder) argv.push(String(args.folder));
      if (args.names !== false) argv.push('--names');
      const result = await runCli(cli, argv, { project });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_probe': {
      const result = await runCli(cli, ['probe', '--json'], { project });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_verify': {
      const argv = ['verify', String(args.film)];
      if (args.json) argv.push('--json');
      const result = await runCli(cli, argv, { project, timeoutMs: 300000 });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_render': {
      const argv = ['render', String(args.film)];
      if (args.output) argv.push(String(args.output));
      if (args.from) argv.push('--from', String(args.from));
      if (args.to) argv.push('--to', String(args.to));
      if (Array.isArray(args.extraArgs)) argv.push(...args.extraArgs.map(String));
      const result = await runCli(cli, argv, { project, timeoutMs: 600000 });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_still': {
      if (!project) {
        return textResult(
          'No Bloodshot project checkout found. Pass project=/path/to/bloodshot-checkout (with scripts/bloodshot) or run from inside the checkout.',
          true,
        );
      }
      let bin = filmBinaryPath(project, String(args.film));
      let buildNote = '';
      if (!bin) {
        const build = await runCli(cli, ['verify', String(args.film)], { project, timeoutMs: 300000 });
        buildNote = formatRun(build) + '\n\n';
        bin = filmBinaryPath(project, String(args.film));
      }
      if (!bin) {
        return textResult(buildNote + `Built film binary not found at target/${args.film}.`, true);
      }
      const outDir = args.outDir ? String(args.outDir) : path.join('target', `${args.film}-stills`);
      const argv = ['--stills', outDir, '--at', String(args.at)];
      if (Array.isArray(args.set)) {
        for (const s of args.set) argv.push('--set', String(s));
      }
      if (Array.isArray(args.extraArgs)) argv.push(...args.extraArgs.map(String));
      const result = await runProcess(bin, argv, { cwd: project, timeoutMs: 600000 });
      const formatted = buildNote + formatRun({ ...result, ok: result.code === 0, command: [bin, ...argv].join(' ') });
      return textResult(formatted, result.code !== 0);
    }

    case 'bloodshot_qa': {
      const argv = ['qa'];
      if (Array.isArray(args.args)) argv.push(...args.args.map(String));
      if (args.json) argv.push('--json');
      const result = await runCli(cli, argv, { project, timeoutMs: 300000 });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_run': {
      const argv = [String(args.subcommand)];
      if (Array.isArray(args.args)) argv.push(...args.args.map(String));
      const timeoutMs = Number.isFinite(args.timeoutMs) ? Math.max(1000, Math.floor(args.timeoutMs)) : 180000;
      const result = await runCli(cli, argv, { project, timeoutMs });
      return textResult(formatRun(result), !result.ok);
    }

    case 'bloodshot_reference': {
      const kind = args.kind || (args.name ? 'reference' : 'all');
      if (kind === 'all') {
        const sections = {};
        for (const k of ['reference', 'example', 'doc', 'script']) {
          sections[k] = listFilesRecursive(referenceRoot(k));
        }
        return jsonResult({ sections });
      }
      const root = referenceRoot(kind);
      const files = listFilesRecursive(root);
      if (!args.name) {
        return jsonResult({ kind, root: path.relative(PAYLOAD_DIR, root), files });
      }
      const rel = String(args.name).replace(/^\/+/, '');
      // Allow a prefixed path like "examples/copper_relay.blood" or "references/camera.md".
      let target = safeResolveWithin(root, rel);
      if (!target || !exists(target)) {
        const prefixed = path.join(SKILL_DIR, rel);
        const alt = safeResolveWithin(PAYLOAD_DIR, path.relative(PAYLOAD_DIR, prefixed));
        if (alt && exists(alt) && fs.statSync(alt).isFile()) target = alt;
      }
      if (!target || !exists(target) || !fs.statSync(target).isFile()) {
        return textResult(`Not found: ${args.name} (kind=${kind}). Available: ${files.join(', ')}`, true);
      }
      const content = fs.readFileSync(target, 'utf8');
      return textResult(`# ${path.relative(PAYLOAD_DIR, target)}\n\n${content}`);
    }

    default:
      return textResult(`Unknown tool: ${name}`, true);
  }
}

// ---------------------------------------------------------------------------
// JSON-RPC stdio transport
// ---------------------------------------------------------------------------

function send(message) {
  process.stdout.write(JSON.stringify(message) + '\n');
}

function sendResult(id, result) {
  send({ jsonrpc: '2.0', id, result });
}

function sendError(id, code, message, data) {
  send({ jsonrpc: '2.0', id, error: data === undefined ? { code, message } : { code, message, data } });
}

async function handleMessage(message) {
  if (!message || typeof message !== 'object') return;
  const { id, method, params } = message;
  const isNotification = id === undefined || id === null;

  try {
    if (method === 'initialize') {
      const requested = params?.protocolVersion;
      const protocolVersion = typeof requested === 'string' ? requested : DEFAULT_PROTOCOL_VERSION;
      sendResult(id, {
        protocolVersion,
        capabilities: { tools: { listChanged: false } },
        serverInfo: { name: SERVER_NAME, version: SERVER_VERSION },
      });
      return;
    }

    if (method === 'notifications/initialized' || method === 'initialized') {
      return; // notification, no response
    }

    if (method === 'ping') {
      sendResult(id, {});
      return;
    }

    if (method === 'tools/list') {
      sendResult(id, { tools: TOOLS });
      return;
    }

    if (method === 'tools/call') {
      const toolName = params?.name;
      const toolArgs = params?.arguments && typeof params.arguments === 'object' ? params.arguments : {};
      if (!TOOLS.some((t) => t.name === toolName)) {
        sendError(id, -32602, `Unknown tool: ${toolName}`);
        return;
      }
      try {
        const result = await callTool(toolName, toolArgs);
        sendResult(id, result);
      } catch (error) {
        sendResult(id, textResult(`Tool ${toolName} failed: ${error?.stack || error}`, true));
      }
      return;
    }

    if (method === 'resources/list') {
      sendResult(id, { resources: [] });
      return;
    }

    if (method === 'prompts/list') {
      sendResult(id, { prompts: [] });
      return;
    }

    if (!isNotification) {
      sendError(id, -32601, `Method not found: ${method}`);
    }
  } catch (error) {
    if (!isNotification) sendError(id, -32603, String(error?.message || error));
  }
}

let buffer = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (chunk) => {
  buffer += chunk;
  let newlineIndex;
  while ((newlineIndex = buffer.indexOf('\n')) >= 0) {
    const line = buffer.slice(0, newlineIndex).trim();
    buffer = buffer.slice(newlineIndex + 1);
    if (!line) continue;
    let message;
    try {
      message = JSON.parse(line);
    } catch {
      continue;
    }
    handleMessage(message).catch(() => {});
  }
});

process.stdin.on('end', () => {
  // Flush any trailing line without a newline.
  const line = buffer.trim();
  if (line) {
    try {
      handleMessage(JSON.parse(line)).catch(() => {});
    } catch {}
  }
  setTimeout(() => process.exit(0), 50);
});
