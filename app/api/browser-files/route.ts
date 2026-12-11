import { NextRequest, NextResponse } from 'next/server';
import fs from 'node:fs/promises';
import path from 'node:path';

const ALLOWED_FILES: Record<string, { path: string; language: string; summary: string }> = {
  'browser/VERSION': {
    path: 'browser/VERSION',
    language: 'text',
    summary: 'Single source of truth for the Kestrel Browser release version.',
  },
  'browser/Cargo.toml': {
    path: 'browser/Cargo.toml',
    language: 'toml',
    summary: 'Root Rust workspace manifest linking all registry crates.',
  },
  'browser/src/main.rs': {
    path: 'browser/src/main.rs',
    language: 'rust',
    summary: 'Application entry point bootstrapping ModuleRegistry and Chromium host.',
  },
  'browser/crates/core-registry/src/lib.rs': {
    path: 'browser/crates/core-registry/src/lib.rs',
    language: 'rust',
    summary: 'Trait-based BrowserModule, UiSlot, and command dispatch registry.',
  },
  'browser/crates/chromium-engine/src/lib.rs': {
    path: 'browser/crates/chromium-engine/src/lib.rs',
    language: 'rust',
    summary: 'Windows Chromium (CEF) renderer adapter and tab process manager.',
  },
  'browser/crates/window-chrome/src/layout.rs': {
    path: 'browser/crates/window-chrome/src/layout.rs',
    language: 'rust',
    summary: 'Multi-webview layout geometry calculator for chrome bar, vertical rail, and split view.',
  },
  'browser/crates/window-chrome/src/lib.rs': {
    path: 'browser/crates/window-chrome/src/lib.rs',
    language: 'rust',
    summary: 'Native Win32 frameless window frame, DWM Mica Alt backdrop, and corner rounding.',
  },
  'browser/crates/modules-builtin/src/lib.rs': {
    path: 'browser/crates/modules-builtin/src/lib.rs',
    language: 'rust',
    summary: 'Pluggable Vertical Tabs, Split View, Privacy Shield, and Command Palette.',
  },
  'browser/crates/ui-tokens/Cargo.toml': {
    path: 'browser/crates/ui-tokens/Cargo.toml',
    language: 'toml',
    summary: 'Rust styling crate dependencies: lightningcss, palette, and maud.',
  },
  'browser/crates/ui-tokens/src/lib.rs': {
    path: 'browser/crates/ui-tokens/src/lib.rs',
    language: 'rust',
    summary: 'Rust styling engine (lightningcss + palette + maud) and theme tokens.',
  },
  'browser/ui/styles/global.css': {
    path: 'browser/ui/styles/global.css',
    language: 'css',
    summary: 'Global styling UI code shared by Chromium chrome and simulator.',
  },
  'browser/alpha.md': {
    path: 'browser/alpha.md',
    language: 'markdown',
    summary: 'Alpha phase milestones (0.1.0-alpha.1 to 0.1.0-alpha.4) and Beta gate.',
  },
  'browser/beta.md': {
    path: 'browser/beta.md',
    language: 'markdown',
    summary: 'Beta roadmap (0.2.0-beta.1+) activated after Alpha verification.',
  },
  '.github/workflows/cargo-ci.yml': {
    path: '.github/workflows/cargo-ci.yml',
    language: 'yaml',
    summary: 'Cargo CI workflow running rustfmt, clippy, tests, and Windows x64 builds.',
  },
  '.github/workflows/release.yml': {
    path: '.github/workflows/release.yml',
    language: 'yaml',
    summary: 'Automated Windows Rust build and GitHub Release publishing workflow.',
  },
  'browser/rust-toolchain.toml': {
    path: 'browser/rust-toolchain.toml',
    language: 'toml',
    summary: 'Pinned Rust stable toolchain, components, and Windows MSVC target.',
  },
  'browser/.cargo/config.toml': {
    path: 'browser/.cargo/config.toml',
    language: 'toml',
    summary: 'Cargo Windows x64 target and static CRT linkage settings.',
  },
};

export async function GET(req: NextRequest) {
  const fileKey = req.nextUrl.searchParams.get('file');
  const rootDir = process.cwd();

  if (!fileKey) {
    const files = Object.entries(ALLOWED_FILES).map(([key, meta]) => ({
      key,
      language: meta.language,
      summary: meta.summary,
    }));
    return NextResponse.json({ files });
  }

  const entry = ALLOWED_FILES[fileKey];
  if (!entry) {
    return NextResponse.json({ error: 'Requested file is not in allowlist.' }, { status: 404 });
  }

  try {
    const fullPath = path.resolve(rootDir, entry.path);
    const content = await fs.readFile(fullPath, 'utf-8');
    return NextResponse.json({
      key: fileKey,
      language: entry.language,
      summary: entry.summary,
      content,
    });
  } catch {
    return NextResponse.json({ error: 'Unable to read workspace file.' }, { status: 500 });
  }
}
