import { PROJECT_META } from './version';

export type UiSlot =
  | 'TitleBar'
  | 'TabStrip'
  | 'Omnibox'
  | 'Sidebar'
  | 'ToolbarAction'
  | 'ContentOverlay';

export interface BrowserModuleSpec {
  id: string;
  name: string;
  crateName: string;
  version: string;
  slot: UiSlot;
  description: string;
  commands: string[];
  enabledByDefault: boolean;
  coreModule: boolean;
}

export interface BrowserTab {
  id: number;
  title: string;
  url: string;
  pinned: boolean;
  group?: string;
  history: string[];
  historyIndex: number;
  blockedTrackers: number;
}

export interface AlphaPhase {
  id: string;
  phase: string;
  versionTarget: string;
  title: string;
  deliverables: string[];
  verified: boolean;
}

export const INITIAL_MODULES: BrowserModuleSpec[] = [
  {
    id: 'core.window_chrome',
    name: 'Windows Custom Chrome',
    crateName: 'window-chrome',
    version: PROJECT_META.version,
    slot: 'TitleBar',
    description:
      'Frameless Win32 caption drag, edge resize hit-testing, and Windows 11 DWM Mica Alt backdrop.',
    commands: ['window.toggle_maximize', 'window.minimize', 'window.set_theme', 'window.set_tab_layout'],
    enabledByDefault: true,
    coreModule: true,
  },
  {
    id: 'core.chromium',
    name: 'Chromium Engine Host',
    crateName: 'chromium-engine',
    version: PROJECT_META.version,
    slot: 'Omnibox',
    description:
      'Multi-process Chromium Embedded Framework (CEF BSD) renderer, sandboxing, and tab navigation stack.',
    commands: ['tab.create', 'tab.close', 'tab.navigate', 'tab.activate', 'engine.config'],
    enabledByDefault: true,
    coreModule: true,
  },
  {
    id: 'mod.vertical_tabs',
    name: 'Vertical Tab Rail',
    crateName: 'modules-builtin',
    version: PROJECT_META.version,
    slot: 'TabStrip',
    description: 'Collapsible left tab rail with workspace groups and compact pinning.',
    commands: ['tabs.toggle_rail'],
    enabledByDefault: true,
    coreModule: false,
  },
  {
    id: 'mod.split_view',
    name: 'Split Viewport',
    crateName: 'modules-builtin',
    version: PROJECT_META.version,
    slot: 'ContentOverlay',
    description: 'Side-by-side dual Chromium viewport tiling inside a single browser window.',
    commands: ['split.enable', 'split.clear'],
    enabledByDefault: true,
    coreModule: false,
  },
  {
    id: 'mod.privacy_shield',
    name: 'Tracker & Script Shield',
    crateName: 'modules-builtin',
    version: PROJECT_META.version,
    slot: 'ToolbarAction',
    description: 'Zero-telemetry request filter blocking third-party ad beacons and trackers.',
    commands: ['shield.stats', 'shield.record_block'],
    enabledByDefault: true,
    coreModule: false,
  },
  {
    id: 'mod.command_palette',
    name: 'Command Launcher',
    crateName: 'modules-builtin',
    version: PROJECT_META.version,
    slot: 'Omnibox',
    description: 'Keyboard-first command palette bound to Ctrl+K for browser and module actions.',
    commands: ['palette.actions'],
    enabledByDefault: true,
    coreModule: false,
  },
];

export const INITIAL_TABS: BrowserTab[] = [
  {
    id: 1,
    title: 'Kestrel Start',
    url: 'kestrel://start',
    pinned: true,
    group: 'Core',
    history: ['kestrel://start'],
    historyIndex: 0,
    blockedTrackers: 0,
  },
  {
    id: 2,
    title: 'Module Registry',
    url: 'kestrel://registry',
    pinned: false,
    group: 'Architecture',
    history: ['kestrel://registry'],
    historyIndex: 0,
    blockedTrackers: 0,
  },
  {
    id: 3,
    title: 'Rust Source',
    url: 'kestrel://rust',
    pinned: false,
    group: 'Architecture',
    history: ['kestrel://rust'],
    historyIndex: 0,
    blockedTrackers: 0,
  },
  {
    id: 4,
    title: 'Alpha Roadmap',
    url: 'kestrel://roadmap',
    pinned: false,
    group: 'Release',
    history: ['kestrel://roadmap'],
    historyIndex: 0,
    blockedTrackers: 0,
  },
];

export const INITIAL_ALPHA_PHASES: AlphaPhase[] = [
  {
    id: 'alpha-1',
    phase: 'Phase 1',
    versionTarget: '0.1.0-alpha.1',
    title: 'Core Registry & Version Sync',
    deliverables: [
      'Trait-based ModuleRegistry in browser/crates/core-registry',
      'Shared global CSS tokens in browser/ui/styles/global.css',
      'Single version source in browser/VERSION synced to Cargo and UI',
    ],
    verified: true,
  },
  {
    id: 'alpha-2',
    phase: 'Phase 2',
    versionTarget: '0.1.0-alpha.2',
    title: 'Windows Chromium Multi-WebView & IPC Bridge',
    deliverables: [
      'Isolated child WebViews per tab via wry::build_as_child + tao',
      'Rust-to-UI asynchronous IPC command dispatch channel',
      'URL normalization, history stack, and tracker request blocking',
    ],
    verified: true,
  },
  {
    id: 'alpha-3',
    phase: 'Phase 3',
    versionTarget: '0.1.0-alpha.4',
    title: 'Custom DWM Chrome, Rust Styling & Pluggable Modules',
    deliverables: [
      'lightningcss + palette + maud Rust CSS compiler & reusable UI components',
      'Win32 DWM Mica Alt backdrop, rounded corners, and split-view layout math',
      'Vertical Tab Rail, Split Viewport, Privacy Shield, and Command Launcher modules',
    ],
    verified: true,
  },
  {
    id: 'alpha-4',
    phase: 'Phase 4',
    versionTarget: '0.1.0-alpha.4',
    title: 'Alpha Verification & Automated GitHub Release',
    deliverables: [
      'Passing cargo test --workspace and clippy on windows-latest',
      'Automated versioned ZIP archive published to GitHub Releases',
      'Transition approval from browser/alpha.md to browser/beta.md',
    ],
    verified: false,
  },
];

export function normalizeNavigationTarget(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return 'kestrel://start';
  if (
    trimmed.startsWith('kestrel://') ||
    trimmed.startsWith('https://') ||
    trimmed.startsWith('http://')
  ) {
    return trimmed;
  }
  if (trimmed.includes('.') && !trimmed.includes(' ')) {
    return `https://${trimmed}`;
  }
  return `https://duckduckgo.com/?q=${encodeURIComponent(trimmed)}`;
}

export function deriveTabTitle(url: string): string {
  if (url === 'kestrel://start') return 'Kestrel Start';
  if (url === 'kestrel://registry') return 'Module Registry';
  if (url === 'kestrel://rust') return 'Rust Source';
  if (url === 'kestrel://roadmap') return 'Alpha Roadmap';
  if (url === 'kestrel://release') return 'GitHub Release';
  try {
    const parsed = new URL(url);
    return parsed.hostname.replace(/^www\./, '') || url;
  } catch {
    return url;
  }
}
