'use client';

import React, { useEffect, useState } from 'react';
import {
  ArrowUpRight,
  Check,
  Code2,
  Compass,
  FolderGit2,
  GitBranch,
  Layers,
  Lock,
  Play,
  ShieldCheck,
} from 'lucide-react';
import {
  AlphaPhase,
  BrowserModuleSpec,
  BrowserTab,
} from '@/lib/simulator-registry';
import { PROJECT_META } from '@/lib/version';
import { SectionHeading } from '@/components/ui/BrowserControls';

interface WorkspaceFileItem {
  key: string;
  language: string;
  summary: string;
}

interface WorkspaceFileDetail extends WorkspaceFileItem {
  content: string;
}

interface BrowserPageContentProps {
  tab: BrowserTab;
  modules: BrowserModuleSpec[];
  moduleStates: Record<string, boolean>;
  alphaPhases: AlphaPhase[];
  onToggleModule: (moduleId: string) => void;
  onDispatchCommand: (command: string) => string;
  onNavigate: (url: string) => void;
  onToggleAlphaPhase: (phaseId: string) => void;
  onVerifyAllAlpha: () => void;
  onSimulateTrackerBlock: (tabId: number) => void;
}

export function BrowserPageContent({
  tab,
  modules,
  moduleStates,
  alphaPhases,
  onToggleModule,
  onDispatchCommand,
  onNavigate,
  onToggleAlphaPhase,
  onVerifyAllAlpha,
  onSimulateTrackerBlock,
}: BrowserPageContentProps) {
  const [startQuery, setStartQuery] = useState('');
  const [lastDispatchOutput, setLastDispatchOutput] = useState<string>('');
  const [files, setFiles] = useState<WorkspaceFileItem[]>([]);
  const [selectedFileKey, setSelectedFileKey] = useState<string>('browser/src/main.rs');
  const [selectedFile, setSelectedFile] = useState<WorkspaceFileDetail | null>(null);
  const [fileLoading, setFileLoading] = useState(false);
  const [fileError, setFileError] = useState<string | null>(null);

  useEffect(() => {
    if (tab.url !== 'kestrel://rust') return;
    let cancelled = false;

    async function loadList() {
      try {
        const res = await fetch('/api/browser-files');
        if (!res.ok) throw new Error('Failed to load workspace file index');
        const data = (await res.json()) as { files: WorkspaceFileItem[] };
        if (!cancelled) {
          setFiles(data.files);
        }
      } catch (err) {
        if (!cancelled) {
          setFileError(err instanceof Error ? err.message : 'Unable to load file index');
        }
      }
    }

    loadList();
    return () => {
      cancelled = true;
    };
  }, [tab.url]);

  useEffect(() => {
    if (tab.url !== 'kestrel://rust') return;
    let cancelled = false;

    async function loadFile() {
      setFileLoading(true);
      setFileError(null);
      try {
        const res = await fetch(`/api/browser-files?file=${encodeURIComponent(selectedFileKey)}`);
        if (!res.ok) throw new Error('Unable to read selected file');
        const data = (await res.json()) as WorkspaceFileDetail;
        if (!cancelled) {
          setSelectedFile(data);
        }
      } catch (err) {
        if (!cancelled) {
          setFileError(err instanceof Error ? err.message : 'Unable to load file contents');
        }
      } finally {
        if (!cancelled) {
          setFileLoading(false);
        }
      }
    }

    loadFile();
    return () => {
      cancelled = true;
    };
  }, [tab.url, selectedFileKey]);

  if (tab.url === 'kestrel://start') {
    const quickLinks = [
      {
        title: 'Module Registry',
        url: 'kestrel://registry',
        meta: 'core-registry · 6 modules',
        icon: Layers,
      },
      {
        title: 'Rust Source Tree',
        url: 'kestrel://rust',
        meta: 'browser/ · Cargo workspace',
        icon: Code2,
      },
      {
        title: 'Alpha to Beta Roadmap',
        url: 'kestrel://roadmap',
        meta: 'alpha.md · 4 phases',
        icon: GitBranch,
      },
      {
        title: 'GitHub Release Pipeline',
        url: 'kestrel://release',
        meta: `v${PROJECT_META.version} · windows-x64`,
        icon: FolderGit2,
      },
      {
        title: 'Chromium Embedded Docs',
        url: 'https://bitbucket.org/chromiumembedded/cef',
        meta: 'BSD-3-Clause · CEF host',
        icon: Compass,
      },
      {
        title: 'Rust Windows Crate',
        url: 'https://microsoft.github.io/windows-rs',
        meta: 'Win32 DWM Mica API',
        icon: ShieldCheck,
      },
    ];

    return (
      <div className="mx-auto max-w-4xl px-6 py-8">
        <div className="mb-8">
          <p className="text-xs font-medium text-[var(--kestrel-text-muted)]">
            {PROJECT_META.name} · v{PROJECT_META.version} · {PROJECT_META.chromiumTarget}
          </p>
          <h1 className="mt-2 text-2xl font-bold tracking-tight text-[var(--kestrel-text)]">
            Windows Chromium shell engineered in Rust
          </h1>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-[var(--kestrel-text-muted)]">
            The main browser codebase lives in <code className="text-xs">browser/</code> using
            Rust (<code className="text-xs">tao</code> + <code className="text-xs">wry</code>{' '}
            Chromium) styled with <code className="text-xs">lightningcss</code>,{' '}
            <code className="text-xs">palette</code>, and <code className="text-xs">maud</code>.
            This web view is strictly an interactive simulator.
          </p>
        </div>

        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (startQuery.trim()) {
              onNavigate(startQuery);
            }
          }}
          className="mb-8"
        >
          <label htmlFor={`start-search-${tab.id}`} className="sr-only">
            Navigate or search
          </label>
          <div className="kestrel-omnibox flex items-center gap-3 px-4 py-2.5">
            <Compass className="h-4 w-4 shrink-0 text-[var(--kestrel-text-muted)]" />
            <input
              id={`start-search-${tab.id}`}
              type="text"
              value={startQuery}
              onChange={(e) => setStartQuery(e.target.value)}
              placeholder="Enter kestrel:// route, domain (e.g. rust-lang.org), or search term"
              className="w-full bg-transparent text-sm text-[var(--kestrel-text)] outline-none placeholder:text-[var(--kestrel-text-muted)]"
            />
            <button
              type="submit"
              className="whitespace-nowrap shrink-0 rounded-md bg-[var(--kestrel-accent)] px-3 py-1.5 text-xs font-medium text-white transition-opacity hover:opacity-90"
            >
              Navigate
            </button>
          </div>
        </form>

        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {quickLinks.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.url}
                type="button"
                onClick={() => onNavigate(item.url)}
                className="group flex flex-col justify-between rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] p-4 text-left transition-colors duration-150 hover:border-[var(--kestrel-border-strong)] hover:bg-[var(--kestrel-surface-elevated)]"
              >
                <div className="flex items-start justify-between gap-2">
                  <Icon className="h-4 w-4 shrink-0 text-[var(--kestrel-accent)]" />
                  <ArrowUpRight className="h-3.5 w-3.5 shrink-0 text-[var(--kestrel-text-muted)] opacity-0 transition-opacity group-hover:opacity-100" />
                </div>
                <div className="mt-4">
                  <div className="text-sm font-semibold text-[var(--kestrel-text)]">
                    {item.title}
                  </div>
                  <div className="mt-0.5 text-xs text-[var(--kestrel-text-muted)]">{item.meta}</div>
                </div>
              </button>
            );
          })}
        </div>

        <div className="mt-8 grid grid-cols-2 gap-4 border-t border-[var(--kestrel-border)] pt-6 sm:grid-cols-4">
          <div>
            <div className="text-xs text-[var(--kestrel-text-muted)]">Project Version</div>
            <div className="tabular-nums mt-1 text-sm font-semibold text-[var(--kestrel-text)]">
              {PROJECT_META.version}
            </div>
          </div>
          <div>
            <div className="text-xs text-[var(--kestrel-text-muted)]">Registered Modules</div>
            <div className="tabular-nums mt-1 text-sm font-semibold text-[var(--kestrel-text)]">
              {Object.values(moduleStates).filter(Boolean).length} / {modules.length} active
            </div>
          </div>
          <div>
            <div className="text-xs text-[var(--kestrel-text-muted)]">Target Toolchain</div>
            <div className="tabular-nums mt-1 text-sm font-semibold text-[var(--kestrel-text)]">
              {PROJECT_META.rustToolchain}
            </div>
          </div>
          <div>
            <div className="text-xs text-[var(--kestrel-text-muted)]">License Model</div>
            <div className="mt-1 text-sm font-semibold text-[var(--kestrel-text)]">
              100% Free &amp; Open Source
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (tab.url === 'kestrel://registry') {
    return (
      <div className="mx-auto max-w-4xl px-6 py-6">
        <SectionHeading
          title="Rust Module Registry"
          subtitle="Toggle pluggable modules or dispatch commands across browser/crates/core-registry."
          action={
            <span className="tabular-nums text-xs text-[var(--kestrel-text-muted)]">
              {Object.values(moduleStates).filter(Boolean).length} of {modules.length} enabled
            </span>
          }
        />

        <div className="mt-5 divide-y divide-[var(--kestrel-border)] border-b border-[var(--kestrel-border)]">
          {modules.map((mod) => {
            const active = Boolean(moduleStates[mod.id]);
            return (
              <div
                key={mod.id}
                className="flex flex-col justify-between gap-4 py-4 sm:flex-row sm:items-center"
              >
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="text-sm font-semibold text-[var(--kestrel-text)]">
                      {mod.name}
                    </span>
                    <span className="text-xs text-[var(--kestrel-text-muted)]">
                      {mod.id} · {mod.crateName} · Slot: {mod.slot}
                    </span>
                  </div>
                  <p className="mt-1 text-xs text-[var(--kestrel-text-muted)]">{mod.description}</p>
                  <div className="mt-2 flex flex-wrap gap-1.5">
                    {mod.commands.map((cmd) => (
                      <button
                        key={cmd}
                        type="button"
                        disabled={!active}
                        onClick={() => setLastDispatchOutput(onDispatchCommand(cmd))}
                        className="inline-flex items-center gap-1 rounded border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] px-2 py-0.5 font-mono text-[11px] text-[var(--kestrel-text)] transition-colors hover:border-[var(--kestrel-accent)] disabled:opacity-40"
                      >
                        <Play className="h-2.5 w-2.5" />
                        {cmd}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="flex shrink-0 items-center gap-3">
                  <span
                    className={`text-xs font-medium ${
                      active ? 'text-emerald-600 dark:text-emerald-400' : 'text-[var(--kestrel-text-muted)]'
                    }`}
                  >
                    {active ? 'Active' : 'Disabled'}
                  </span>
                  <button
                    type="button"
                    disabled={mod.coreModule}
                    onClick={() => onToggleModule(mod.id)}
                    className="whitespace-nowrap shrink-0 rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] px-3 py-1.5 text-xs font-medium text-[var(--kestrel-text)] transition-colors hover:bg-[var(--kestrel-surface-hover)] disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    {mod.coreModule ? 'Core Locked' : active ? 'Disable' : 'Enable'}
                  </button>
                </div>
              </div>
            );
          })}
        </div>

        {lastDispatchOutput ? (
          <div className="mt-5 rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] p-4">
            <div className="text-xs font-medium text-[var(--kestrel-text-muted)]">
              Last Registry Dispatch Response
            </div>
            <pre className="mt-2 overflow-x-auto font-mono text-xs text-[var(--kestrel-text)]">
              {lastDispatchOutput}
            </pre>
          </div>
        ) : null}
      </div>
    );
  }

  if (tab.url === 'kestrel://rust') {
    return (
      <div className="mx-auto max-w-5xl px-6 py-6">
        <SectionHeading
          title="Main Rust & Chromium Workspace"
          subtitle="Live read-only view of files in browser/ and .github/workflows/."
          action={
            <span className="tabular-nums text-xs text-[var(--kestrel-text-muted)]">
              {files.length} workspace files
            </span>
          }
        />

        <div className="mt-5 grid grid-cols-1 gap-5 lg:grid-cols-12">
          <div className="lg:col-span-4">
            <div className="divide-y divide-[var(--kestrel-border)] rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)]">
              {files.map((item) => {
                const isSelected = item.key === selectedFileKey;
                return (
                  <button
                    key={item.key}
                    type="button"
                    onClick={() => setSelectedFileKey(item.key)}
                    className={`flex w-full flex-col px-3.5 py-2.5 text-left transition-colors ${
                      isSelected
                        ? 'bg-[var(--kestrel-accent-soft)] text-[var(--kestrel-accent)]'
                        : 'hover:bg-[var(--kestrel-surface-hover)] text-[var(--kestrel-text)]'
                    }`}
                  >
                    <span className="truncate font-mono text-xs font-medium">{item.key}</span>
                    <span className="mt-0.5 line-clamp-1 text-[11px] text-[var(--kestrel-text-muted)]">
                      {item.summary}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>

          <div className="lg:col-span-8">
            <div className="overflow-hidden rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)]">
              <div className="flex items-center justify-between border-b border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] px-4 py-2.5">
                <span className="font-mono text-xs font-medium text-[var(--kestrel-text)]">
                  {selectedFileKey}
                </span>
                <span className="text-xs text-[var(--kestrel-text-muted)]">
                  {selectedFile?.language ?? 'source'}
                </span>
              </div>
              {fileLoading ? (
                <div className="p-6 text-xs text-[var(--kestrel-text-muted)]">
                  Loading workspace file...
                </div>
              ) : fileError ? (
                <div className="p-6 text-xs text-red-600 dark:text-red-400">{fileError}</div>
              ) : (
                <pre className="max-h-[440px] overflow-auto p-4 font-mono text-xs leading-relaxed text-[var(--kestrel-text)]">
                  {selectedFile?.content ?? ''}
                </pre>
              )}
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (tab.url === 'kestrel://roadmap') {
    const completedCount = alphaPhases.filter((p) => p.verified).length;
    const allAlphaVerified = completedCount === alphaPhases.length;

    return (
      <div className="mx-auto max-w-4xl px-6 py-6">
        <SectionHeading
          title="Alpha Phase Verification (browser/alpha.md)"
          subtitle="Verify all Alpha phases before transitioning to browser/beta.md (0.2.0-beta.1)."
          action={
            <button
              type="button"
              onClick={onVerifyAllAlpha}
              className="whitespace-nowrap shrink-0 rounded-md bg-[var(--kestrel-accent)] px-3 py-1.5 text-xs font-medium text-white transition-opacity hover:opacity-90"
            >
              {allAlphaVerified ? 'All Phases Verified' : 'Verify All Alpha Phases'}
            </button>
          }
        />

        {allAlphaVerified ? (
          <div className="mt-5 rounded-lg border border-emerald-600/30 bg-emerald-500/10 p-4">
            <div className="flex items-start justify-between gap-4">
              <div>
                <div className="text-sm font-semibold text-emerald-700 dark:text-emerald-300">
                  All Alpha phases in browser/alpha.md are verified ({completedCount}/{alphaPhases.length})
                </div>
                <p className="mt-1 text-xs text-[var(--kestrel-text-muted)]">
                  Alpha build v{PROJECT_META.version} has met all milestone gates. You are ready to
                  advance to the next version roadmap in{' '}
                  <code className="font-mono">browser/beta.md</code> (v0.2.0-beta.1).
                </p>
              </div>
              <button
                type="button"
                onClick={() => onNavigate('kestrel://rust')}
                className="whitespace-nowrap shrink-0 rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] px-3 py-1.5 text-xs font-medium text-[var(--kestrel-text)] hover:bg-[var(--kestrel-surface-hover)]"
              >
                Open beta.md
              </button>
            </div>
          </div>
        ) : null}

        <div className="mt-5 divide-y divide-[var(--kestrel-border)] border-b border-[var(--kestrel-border)]">
          {alphaPhases.map((phase) => (
            <div key={phase.id} className="flex items-start justify-between gap-4 py-4">
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="text-sm font-semibold text-[var(--kestrel-text)]">
                    {phase.phase}. {phase.title}
                  </span>
                  <span className="tabular-nums text-xs text-[var(--kestrel-text-muted)]">
                    Target {phase.versionTarget}
                  </span>
                </div>
                <ul className="mt-2 space-y-1 text-xs text-[var(--kestrel-text-muted)]">
                  {phase.deliverables.map((item) => (
                    <li key={item}>· {item}</li>
                  ))}
                </ul>
              </div>
              <button
                type="button"
                onClick={() => onToggleAlphaPhase(phase.id)}
                className={`inline-flex shrink-0 items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium transition-colors ${
                  phase.verified
                    ? 'border-emerald-600/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300'
                    : 'border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] text-[var(--kestrel-text-muted)] hover:text-[var(--kestrel-text)]'
                }`}
              >
                <Check className="h-3.5 w-3.5" />
                {phase.verified ? 'Verified' : 'Mark Verified'}
              </button>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (tab.url === 'kestrel://release') {
    return (
      <div className="mx-auto max-w-4xl px-6 py-6">
        <SectionHeading
          title="Automated GitHub Build & Release"
          subtitle="Triggered automatically on main pushes to browser/** via .github/workflows/release.yml."
          action={
            <span className="tabular-nums text-xs font-medium text-[var(--kestrel-accent)]">
              v{PROJECT_META.version}
            </span>
          }
        />

        <div className="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] p-4">
            <div className="text-xs text-[var(--kestrel-text-muted)]">Version Source of Truth</div>
            <div className="mt-1 font-mono text-sm font-semibold text-[var(--kestrel-text)]">
              browser/VERSION → {PROJECT_META.version}
            </div>
            <p className="mt-2 text-xs text-[var(--kestrel-text-muted)]">
              Verified against browser/Cargo.toml during CI before compilation begins.
            </p>
          </div>
          <div className="rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] p-4">
            <div className="text-xs text-[var(--kestrel-text-muted)]">GitHub Release Artifact</div>
            <div className="mt-1 truncate font-mono text-sm font-semibold text-[var(--kestrel-text)]">
              {PROJECT_META.githubReleaseAsset}
            </div>
            <p className="mt-2 text-xs text-[var(--kestrel-text-muted)]">
              Automatically published to GitHub Releases when cargo test and release build succeed.
            </p>
          </div>
        </div>
      </div>
    );
  }

  // Simulated external Chromium web viewport
  return (
    <div className="mx-auto max-w-4xl px-6 py-8">
      <div className="rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] p-6">
        <div className="flex flex-wrap items-center justify-between gap-4 border-b border-[var(--kestrel-border)] pb-4">
          <div className="flex items-center gap-2.5">
            <Lock className="h-4 w-4 text-emerald-600 dark:text-emerald-400" />
            <div>
              <div className="text-sm font-semibold text-[var(--kestrel-text)]">{tab.title}</div>
              <div className="font-mono text-xs text-[var(--kestrel-text-muted)]">{tab.url}</div>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => onSimulateTrackerBlock(tab.id)}
              className="whitespace-nowrap shrink-0 rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] px-3 py-1.5 text-xs font-medium text-[var(--kestrel-text)] hover:bg-[var(--kestrel-surface-hover)]"
            >
              Simulate Blocked Tracker ({tab.blockedTrackers})
            </button>
            <button
              type="button"
              onClick={() => onNavigate('kestrel://start')}
              className="whitespace-nowrap shrink-0 rounded-md bg-[var(--kestrel-accent)] px-3 py-1.5 text-xs font-medium text-white hover:opacity-90"
            >
              Return Home
            </button>
          </div>
        </div>

        <div className="mt-6 space-y-4">
          <p className="text-sm leading-relaxed text-[var(--kestrel-text-muted)]">
            Simulated Chromium CEF viewport for <span className="font-medium text-[var(--kestrel-text)]">{tab.url}</span>.
            In the native Windows binary (<code className="text-xs">kestrel-browser.exe</code>),
            this surface is rendered by Chromium&apos;s sandboxed GPU compositor inside the Win32
            frameless Mica frame.
          </p>
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div className="rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] p-3.5">
              <div className="text-xs text-[var(--kestrel-text-muted)]">Renderer Process</div>
              <div className="mt-1 text-sm font-semibold text-[var(--kestrel-text)]">
                Chromium 134 Sandboxed
              </div>
            </div>
            <div className="rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] p-3.5">
              <div className="text-xs text-[var(--kestrel-text-muted)]">Trackers Intercepted</div>
              <div className="tabular-nums mt-1 text-sm font-semibold text-[var(--kestrel-text)]">
                {tab.blockedTrackers} blocked
              </div>
            </div>
            <div className="rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] p-3.5">
              <div className="text-xs text-[var(--kestrel-text-muted)]">User-Agent Token</div>
              <div className="mt-1 font-mono text-xs font-medium text-[var(--kestrel-text)]">
                Kestrel/{PROJECT_META.version}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
