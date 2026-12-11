export const PROJECT_META = {
  name: 'Kestrel Browser',
  version: '0.2.0-beta.1',
  channel: 'beta' as const,
  phaseDoc: 'browser/beta.md',
  nextPhaseDoc: 'browser/beta.md',
  githubArtifactPrefix: 'kestrel-browser-windows-x64',
  githubReleaseAsset: 'kestrel-browser-windows-x64-v0.2.0-beta.1-portable.zip',
  rustToolchain: 'x86_64-pc-windows-msvc',
  chromiumTarget: 'Bundled Chromium/CEF Rust (tao + cef + lightningcss + palette + maud)',
} as const;
