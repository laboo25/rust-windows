'use client';

import React, { useCallback, useEffect, useMemo, useState } from 'react';
import Image from 'next/image';
import { motion } from 'motion/react';
import {
  ArrowLeft,
  ArrowRight,
  Columns2,
  Lock,
  Maximize2,
  Minimize2,
  Minus,
  Moon,
  PanelLeft,
  Pin,
  Plus,
  RotateCw,
  Shield,
  Square,
  Sun,
  X,
} from 'lucide-react';
import lightBackdrop from '@/src/assets/images/windows_backdrop_light_1796931868582.jpg';
import darkBackdrop from '@/src/assets/images/windows_backdrop_dark_1796931870655.jpg';
import {
  AlphaPhase,
  BrowserTab,
  deriveTabTitle,
  INITIAL_ALPHA_PHASES,
  INITIAL_MODULES,
  INITIAL_TABS,
  normalizeNavigationTarget,
} from '@/lib/simulator-registry';
import { PROJECT_META } from '@/lib/version';
import { ChromeIconButton } from '@/components/ui/BrowserControls';
import { BrowserPageContent } from './BrowserPageContent';
import { CommandPaletteModal, PaletteAction } from './CommandPaletteModal';

export function KestrelSimulator() {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [tabs, setTabs] = useState<BrowserTab[]>(INITIAL_TABS);
  const [activeTabId, setActiveTabId] = useState<number>(1);
  const [splitTabId, setSplitTabId] = useState<number | null>(null);
  const [tabLayout, setTabLayout] = useState<'horizontal' | 'vertical'>('horizontal');
  const [verticalCollapsed, setVerticalCollapsed] = useState(false);
  const [windowState, setWindowState] = useState<'normal' | 'maximized' | 'minimized' | 'closed'>('normal');
  const [omniboxDraft, setOmniboxDraft] = useState<string | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [alphaPhases, setAlphaPhases] = useState<AlphaPhase[]>(INITIAL_ALPHA_PHASES);
  const [moduleStates, setModuleStates] = useState<Record<string, boolean>>(() => {
    const map: Record<string, boolean> = {};
    for (const m of INITIAL_MODULES) {
      map[m.id] = m.enabledByDefault;
    }
    return map;
  });

  const activeTab = useMemo(
    () => tabs.find((t) => t.id === activeTabId) ?? tabs[0],
    [tabs, activeTabId]
  );

  const splitTab = useMemo(
    () => (splitTabId ? tabs.find((t) => t.id === splitTabId) ?? null : null),
    [tabs, splitTabId]
  );

  const omniboxValue = omniboxDraft ?? activeTab.url;

  useEffect(() => {
    const root = document.documentElement;
    if (theme === 'dark') {
      root.classList.add('dark');
      root.setAttribute('data-theme', 'dark');
    } else {
      root.classList.remove('dark');
      root.setAttribute('data-theme', 'light');
    }
  }, [theme]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        if (moduleStates['mod.command_palette']) {
          e.preventDefault();
          setPaletteOpen((prev) => !prev);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [moduleStates]);

  const navigateTab = useCallback((tabId: number, rawInput: string) => {
    const url = normalizeNavigationTarget(rawInput);
    const title = deriveTabTitle(url);
    setTabs((prev) =>
      prev.map((t) => {
        if (t.id !== tabId) return t;
        const truncated = t.history.slice(0, t.historyIndex + 1);
        const nextHistory = [...truncated, url];
        return {
          ...t,
          url,
          title,
          history: nextHistory,
          historyIndex: nextHistory.length - 1,
        };
      })
    );
    if (tabId === activeTabId) {
      setOmniboxDraft(null);
    }
  }, [activeTabId]);

  const openOrFocusRoute = useCallback(
    (url: string) => {
      if (windowState === 'minimized' || windowState === 'closed') {
        setWindowState('normal');
      }
      const existing = tabs.find((t) => t.url === url);
      if (existing) {
        setActiveTabId(existing.id);
        setOmniboxDraft(null);
        return;
      }
      navigateTab(activeTab.id, url);
    },
    [tabs, activeTab, navigateTab, windowState]
  );

  const createNewTab = useCallback((initialUrl = 'kestrel://start') => {
    const normalized = normalizeNavigationTarget(initialUrl);
    const nextId = tabs.reduce((max, t) => Math.max(max, t.id), 0) + 1;
    const newTab: BrowserTab = {
      id: nextId,
      title: deriveTabTitle(normalized),
      url: normalized,
      pinned: false,
      history: [normalized],
      historyIndex: 0,
      blockedTrackers: 0,
    };
    setTabs((prev) => [...prev, newTab]);
    setActiveTabId(nextId);
    setOmniboxDraft(null);
    if (windowState === 'minimized' || windowState === 'closed') {
      setWindowState('normal');
    }
  }, [tabs, windowState]);

  const closeTab = useCallback(
    (id: number) => {
      if (tabs.length === 1) {
        navigateTab(id, 'kestrel://start');
        return;
      }
      const idx = tabs.findIndex((t) => t.id === id);
      const remaining = tabs.filter((t) => t.id !== id);
      setTabs(remaining);
      if (splitTabId === id) {
        setSplitTabId(null);
      }
      if (activeTabId === id) {
        const fallback = remaining[Math.max(0, idx - 1)] ?? remaining[0];
        setActiveTabId(fallback.id);
        setOmniboxDraft(null);
      }
    },
    [tabs, activeTabId, splitTabId, navigateTab]
  );

  const togglePinTab = useCallback((id: number) => {
    setTabs((prev) =>
      prev.map((t) => (t.id === id ? { ...t, pinned: !t.pinned } : t))
    );
  }, []);

  const stepHistory = useCallback((delta: number) => {
    setTabs((prev) =>
      prev.map((t) => {
        if (t.id !== activeTab.id) return t;
        const nextIdx = t.historyIndex + delta;
        if (nextIdx < 0 || nextIdx >= t.history.length) return t;
        const nextUrl = t.history[nextIdx];
        return {
          ...t,
          historyIndex: nextIdx,
          url: nextUrl,
          title: deriveTabTitle(nextUrl),
        };
      })
    );
    setOmniboxDraft(null);
  }, [activeTab]);

  const toggleSplitView = useCallback(() => {
    if (!moduleStates['mod.split_view']) return;
    if (splitTabId) {
      setSplitTabId(null);
      return;
    }
    const candidate = tabs.find((t) => t.id !== activeTab.id);
    if (candidate) {
      setSplitTabId(candidate.id);
    } else {
      const nextId = tabs.reduce((max, t) => Math.max(max, t.id), 0) + 1;
      const companion: BrowserTab = {
        id: nextId,
        title: 'Module Registry',
        url: 'kestrel://registry',
        pinned: false,
        history: ['kestrel://registry'],
        historyIndex: 0,
        blockedTrackers: 0,
      };
      setTabs((prev) => [...prev, companion]);
      setSplitTabId(nextId);
    }
  }, [moduleStates, splitTabId, tabs, activeTab]);

  const handleToggleModule = useCallback(
    (moduleId: string) => {
      setModuleStates((prev) => {
        const nextActive = !prev[moduleId];
        if (moduleId === 'mod.vertical_tabs' && !nextActive) {
          setTabLayout('horizontal');
        }
        if (moduleId === 'mod.split_view' && !nextActive) {
          setSplitTabId(null);
        }
        return { ...prev, [moduleId]: nextActive };
      });
    },
    []
  );

  const handleDispatchCommand = useCallback(
    (command: string): string => {
      switch (command) {
        case 'tab.create':
          createNewTab('kestrel://start');
          return JSON.stringify({ module: 'core.chromium', command, status: 'created' }, null, 2);
        case 'window.toggle_maximize':
          setWindowState((s) => (s === 'maximized' ? 'normal' : 'maximized'));
          return JSON.stringify({ module: 'core.window_chrome', command, toggled: true }, null, 2);
        case 'window.minimize':
          setWindowState('minimized');
          return JSON.stringify({ module: 'core.window_chrome', command, minimized: true }, null, 2);
        case 'window.set_theme':
          setTheme((t) => (t === 'light' ? 'dark' : 'light'));
          return JSON.stringify({ module: 'core.window_chrome', command, theme: theme === 'light' ? 'dark' : 'light' }, null, 2);
        case 'window.set_tab_layout':
        case 'tabs.toggle_rail':
          setTabLayout((l) => (l === 'horizontal' ? 'vertical' : 'horizontal'));
          return JSON.stringify({ module: 'mod.vertical_tabs', command, layout: tabLayout === 'horizontal' ? 'vertical' : 'horizontal' }, null, 2);
        case 'split.enable':
          toggleSplitView();
          return JSON.stringify({ module: 'mod.split_view', command, active: true }, null, 2);
        case 'split.clear':
          setSplitTabId(null);
          return JSON.stringify({ module: 'mod.split_view', command, active: false }, null, 2);
        case 'shield.record_block':
          setTabs((prev) =>
            prev.map((t) =>
              t.id === activeTab.id ? { ...t, blockedTrackers: t.blockedTrackers + 1 } : t
            )
          );
          return JSON.stringify({ module: 'mod.privacy_shield', command, blockedDelta: 1 }, null, 2);
        default:
          return JSON.stringify(
            { module: 'core-registry', command, version: PROJECT_META.version, ok: true },
            null,
            2
          );
      }
    },
    [activeTab, createNewTab, tabLayout, theme, toggleSplitView]
  );

  const totalBlocked = useMemo(
    () => tabs.reduce((sum, t) => sum + t.blockedTrackers, 0),
    [tabs]
  );

  const paletteActions: PaletteAction[] = useMemo(
    () => [
      { id: 'new-tab', label: 'New Browser Tab', shortcut: 'Ctrl+T', run: () => createNewTab() },
      {
        id: 'toggle-theme',
        label: `Switch to ${theme === 'light' ? 'Obsidian Dark' : 'Mica Light'} Theme`,
        shortcut: 'Ctrl+Shift+T',
        run: () => setTheme((t) => (t === 'light' ? 'dark' : 'light')),
      },
      {
        id: 'toggle-tabs',
        label: `Switch to ${tabLayout === 'horizontal' ? 'Vertical Tab Rail' : 'Horizontal Tab Strip'}`,
        shortcut: 'Ctrl+B',
        run: () => {
          if (moduleStates['mod.vertical_tabs']) {
            setTabLayout((l) => (l === 'horizontal' ? 'vertical' : 'horizontal'));
          }
        },
      },
      {
        id: 'toggle-split',
        label: splitTabId ? 'Exit Split Viewport' : 'Enable Split Viewport',
        shortcut: 'Ctrl+Alt+S',
        run: toggleSplitView,
      },
      {
        id: 'open-rust',
        label: 'Inspect Rust Workspace (browser/)',
        shortcut: 'Alt+R',
        run: () => openOrFocusRoute('kestrel://rust'),
      },
      {
        id: 'open-roadmap',
        label: 'Open Alpha Roadmap (alpha.md)',
        shortcut: 'Alt+A',
        run: () => openOrFocusRoute('kestrel://roadmap'),
      },
    ],
    [createNewTab, moduleStates, openOrFocusRoute, splitTabId, tabLayout, theme, toggleSplitView]
  );

  const canGoBack = activeTab.historyIndex > 0;
  const canGoForward = activeTab.historyIndex < activeTab.history.length - 1;
  const shieldActive = Boolean(moduleStates['mod.privacy_shield']);
  const verticalAvailable = Boolean(moduleStates['mod.vertical_tabs']);
  const splitAvailable = Boolean(moduleStates['mod.split_view']);
  const alphaVerifiedCount = alphaPhases.filter((p) => p.verified).length;

  return (
    <div className="flex min-h-screen flex-col bg-[var(--kestrel-canvas)] text-[var(--kestrel-text)]">
      {/* Strict 3-Zone Top Bar Contract */}
      <header className="flex h-14 items-center justify-between gap-8 border-b border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] px-6">
        <a
          href="#simulator-stage"
          onClick={(e) => {
            e.preventDefault();
            openOrFocusRoute('kestrel://start');
          }}
          className="whitespace-nowrap shrink-0 text-base font-bold tracking-tight text-[var(--kestrel-text)]"
        >
          Kestrel Browser
        </a>

        <nav className="hidden items-center gap-6 text-sm font-medium text-[var(--kestrel-text-muted)] md:flex">
          <button
            type="button"
            onClick={() => openOrFocusRoute('kestrel://start')}
            className="whitespace-nowrap shrink-0 hover:text-[var(--kestrel-text)] hover:underline"
          >
            Browser Shell
          </button>
          <button
            type="button"
            onClick={() => openOrFocusRoute('kestrel://registry')}
            className="whitespace-nowrap shrink-0 hover:text-[var(--kestrel-text)] hover:underline"
          >
            Module Registry
          </button>
          <button
            type="button"
            onClick={() => openOrFocusRoute('kestrel://rust')}
            className="whitespace-nowrap shrink-0 hover:text-[var(--kestrel-text)] hover:underline"
          >
            Rust Workspace
          </button>
          <button
            type="button"
            onClick={() => openOrFocusRoute('kestrel://roadmap')}
            className="whitespace-nowrap shrink-0 hover:text-[var(--kestrel-text)] hover:underline"
          >
            Alpha Roadmap
          </button>
        </nav>

        <div className="flex shrink-0 items-center gap-3">
          <button
            type="button"
            onClick={() => setPaletteOpen(true)}
            className="whitespace-nowrap shrink-0 rounded-lg bg-[var(--kestrel-accent)] px-4 py-2 text-xs font-medium text-white transition-opacity hover:opacity-90"
          >
            Command Palette
          </button>
        </div>
      </header>

      {/* Main Windows Desktop Simulation Stage */}
      <main id="simulator-stage" className="flex flex-1 flex-col p-4 sm:p-6">
        <div className="mb-3 flex flex-wrap items-center justify-between gap-4 text-xs text-[var(--kestrel-text-muted)]">
          <div>
            Windows Chromium Simulator · v{PROJECT_META.version} · Main Rust project in{' '}
            <code className="font-mono text-[var(--kestrel-text)]">browser/</code>
          </div>
          <div className="tabular-nums">
            Alpha Progress {alphaVerifiedCount}/{alphaPhases.length} · Artifact{' '}
            <code className="font-mono text-[var(--kestrel-text)]">
              {PROJECT_META.githubReleaseAsset}
            </code>
          </div>
        </div>

        {/* Simulated Windows 11 Desktop Canvas */}
        <section
          aria-label="Windows Desktop Simulator"
          className="relative flex flex-1 flex-col justify-between overflow-hidden rounded-xl border border-[var(--kestrel-border-strong)] bg-slate-200 dark:bg-slate-950"
          style={{ minHeight: '680px' }}
        >
          {/* Generated Architectural Desktop Backdrop */}
          <div className="pointer-events-none absolute inset-0">
            <Image
              src={theme === 'light' ? lightBackdrop : darkBackdrop}
              alt="Windows desktop frosted glass backdrop"
              fill
              priority
              referrerPolicy="no-referrer"
              className="object-cover"
            />
          </div>

          {/* Browser Window Container */}
          <div
            className={`relative z-10 flex flex-1 flex-col ${
              windowState === 'maximized' ? 'p-0' : 'p-3 sm:p-6'
            }`}
          >
            {windowState === 'minimized' || windowState === 'closed' ? (
              <div className="m-auto rounded-xl border border-[var(--kestrel-border-strong)] bg-[var(--kestrel-surface)]/95 p-6 text-center shadow-lg backdrop-blur-md">
                <p className="text-sm font-semibold text-[var(--kestrel-text)]">
                  {windowState === 'minimized'
                    ? 'Kestrel Browser is minimized to the taskbar'
                    : 'Kestrel Browser window closed'}
                </p>
                <p className="mt-1 text-xs text-[var(--kestrel-text-muted)]">
                  Click below or select Kestrel Browser on the Windows taskbar to relaunch.
                </p>
                <button
                  type="button"
                  onClick={() => setWindowState('normal')}
                  className="mt-4 rounded-md bg-[var(--kestrel-accent)] px-4 py-2 text-xs font-medium text-white hover:opacity-90"
                >
                  {windowState === 'minimized' ? 'Restore Window' : 'Launch Kestrel Browser'}
                </button>
              </div>
            ) : (
              <motion.div
                initial={{ opacity: 0, scale: 0.99 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.16, ease: [0.16, 1, 0.3, 1] }}
                className={`kestrel-window-shell flex flex-1 flex-col overflow-hidden shadow-2xl ${
                  windowState === 'maximized' ? 'rounded-none border-0' : ''
                }`}
              >
                {/* Custom Win32 Frameless Titlebar + Horizontal Tab Strip */}
                <div className="kestrel-titlebar flex items-center justify-between gap-2 bg-[var(--kestrel-canvas)]/90 px-3 backdrop-blur-md">
                  <div className="flex min-w-0 flex-1 items-center gap-2">
                    <span className="whitespace-nowrap shrink-0 text-xs font-semibold text-[var(--kestrel-text)]">
                      Kestrel
                    </span>
                    <span className="tabular-nums whitespace-nowrap shrink-0 text-[11px] text-[var(--kestrel-text-muted)]">
                      {PROJECT_META.version}
                    </span>

                    {tabLayout === 'horizontal' ? (
                      <div className="ml-2 flex min-w-0 flex-1 items-center gap-1 overflow-x-auto py-1">
                        {tabs.map((t) => {
                          const isActive = t.id === activeTab.id;
                          const isSplit = t.id === splitTabId;
                          return (
                            <div
                              key={t.id}
                              className={`group flex h-7 max-w-[190px] shrink-0 items-center gap-1.5 px-2.5 text-xs ${
                                isActive
                                  ? 'kestrel-tab-active font-medium'
                                  : 'kestrel-tab-idle'
                              }`}
                            >
                              <button
                                type="button"
                                onClick={() => {
                                  setActiveTabId(t.id);
                                  setOmniboxDraft(null);
                                }}
                                className="flex min-w-0 flex-1 items-center gap-1.5 truncate text-left"
                              >
                                {t.pinned ? (
                                  <Pin className="h-3 w-3 shrink-0 text-[var(--kestrel-accent)]" />
                                ) : null}
                                <span className="truncate">{t.title}</span>
                                {isSplit ? (
                                  <span className="text-[10px] text-[var(--kestrel-accent)]">
                                    Split
                                  </span>
                                ) : null}
                              </button>
                              {!t.pinned ? (
                                <button
                                  type="button"
                                  aria-label={`Close ${t.title}`}
                                  onClick={() => closeTab(t.id)}
                                  className="rounded p-0.5 text-[var(--kestrel-text-muted)] opacity-60 hover:bg-[var(--kestrel-surface-hover)] hover:opacity-100"
                                >
                                  <X className="h-3 w-3" />
                                </button>
                              ) : null}
                            </div>
                          );
                        })}
                        <ChromeIconButton label="New Tab" onClick={() => createNewTab()}>
                          <Plus className="h-3.5 w-3.5" />
                        </ChromeIconButton>
                      </div>
                    ) : (
                      <div className="ml-2 truncate text-xs text-[var(--kestrel-text-muted)]">
                        {activeTab.title}
                      </div>
                    )}
                  </div>

                  {/* Win32 Caption Controls */}
                  <div className="flex shrink-0 items-center">
                    <button
                      type="button"
                      aria-label="Minimize Window"
                      onClick={() => setWindowState('minimized')}
                      className="inline-flex h-8 w-10 items-center justify-center text-[var(--kestrel-text-muted)] transition-colors hover:bg-[var(--kestrel-surface-hover)] hover:text-[var(--kestrel-text)]"
                    >
                      <Minus className="h-3.5 w-3.5" />
                    </button>
                    <button
                      type="button"
                      aria-label={windowState === 'maximized' ? 'Restore Window' : 'Maximize Window'}
                      onClick={() =>
                        setWindowState((s) => (s === 'maximized' ? 'normal' : 'maximized'))
                      }
                      className="inline-flex h-8 w-10 items-center justify-center text-[var(--kestrel-text-muted)] transition-colors hover:bg-[var(--kestrel-surface-hover)] hover:text-[var(--kestrel-text)]"
                    >
                      {windowState === 'maximized' ? (
                        <Minimize2 className="h-3.5 w-3.5" />
                      ) : (
                        <Maximize2 className="h-3.5 w-3.5" />
                      )}
                    </button>
                    <button
                      type="button"
                      aria-label="Close Window"
                      onClick={() => setWindowState('closed')}
                      className="inline-flex h-8 w-10 items-center justify-center text-[var(--kestrel-text-muted)] transition-colors hover:bg-red-600 hover:text-white"
                    >
                      <X className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>

                {/* Custom Omnibox & Module Action Toolbar */}
                <div className="kestrel-toolbar flex items-center justify-between gap-3 px-3">
                  <div className="flex shrink-0 items-center gap-1">
                    <ChromeIconButton
                      label="Back"
                      disabled={!canGoBack}
                      onClick={() => stepHistory(-1)}
                    >
                      <ArrowLeft className="h-4 w-4" />
                    </ChromeIconButton>
                    <ChromeIconButton
                      label="Forward"
                      disabled={!canGoForward}
                      onClick={() => stepHistory(1)}
                    >
                      <ArrowRight className="h-4 w-4" />
                    </ChromeIconButton>
                    <ChromeIconButton
                      label="Reload Tab"
                      onClick={() => navigateTab(activeTab.id, activeTab.url)}
                    >
                      <RotateCw className="h-3.5 w-3.5" />
                    </ChromeIconButton>
                  </div>

                  {/* Omnibox */}
                  <form
                    onSubmit={(e) => {
                      e.preventDefault();
                      navigateTab(activeTab.id, omniboxValue);
                    }}
                    className="min-w-0 flex-1"
                  >
                    <label htmlFor="kestrel-omnibox-input" className="sr-only">
                      Address bar
                    </label>
                    <div className="kestrel-omnibox flex h-8 items-center gap-2 px-3">
                      <Lock className="h-3.5 w-3.5 shrink-0 text-[var(--kestrel-text-muted)]" />
                      <input
                        id="kestrel-omnibox-input"
                        type="text"
                        value={omniboxValue}
                        onChange={(e) => setOmniboxDraft(e.target.value)}
                        className="w-full min-w-0 bg-transparent font-mono text-xs text-[var(--kestrel-text)] outline-none"
                      />
                    </div>
                  </form>

                  {/* Registered Toolbar Module Actions */}
                  <div className="flex shrink-0 items-center gap-1">
                    {verticalAvailable ? (
                      <ChromeIconButton
                        label={
                          tabLayout === 'vertical'
                            ? 'Switch to Horizontal Tabs'
                            : 'Switch to Vertical Tab Rail'
                        }
                        active={tabLayout === 'vertical'}
                        onClick={() =>
                          setTabLayout((l) => (l === 'horizontal' ? 'vertical' : 'horizontal'))
                        }
                      >
                        <PanelLeft className="h-4 w-4" />
                      </ChromeIconButton>
                    ) : null}

                    {splitAvailable ? (
                      <ChromeIconButton
                        label={splitTabId ? 'Disable Split Viewport' : 'Enable Split Viewport'}
                        active={Boolean(splitTabId)}
                        onClick={toggleSplitView}
                      >
                        <Columns2 className="h-4 w-4" />
                      </ChromeIconButton>
                    ) : null}

                    {shieldActive ? (
                      <button
                        type="button"
                        onClick={() => openOrFocusRoute('kestrel://registry')}
                        title="Tracker & Script Shield"
                        className="tabular-nums inline-flex h-8 shrink-0 items-center gap-1.5 rounded-md px-2.5 text-xs font-medium text-[var(--kestrel-text-muted)] transition-colors hover:bg-[var(--kestrel-surface-hover)] hover:text-[var(--kestrel-text)]"
                      >
                        <Shield className="h-3.5 w-3.5 text-emerald-600 dark:text-emerald-400" />
                        <span>{totalBlocked}</span>
                      </button>
                    ) : null}

                    <ChromeIconButton
                      label={theme === 'light' ? 'Switch to Obsidian Dark' : 'Switch to Mica Light'}
                      onClick={() => setTheme((t) => (t === 'light' ? 'dark' : 'light'))}
                    >
                      {theme === 'light' ? (
                        <Moon className="h-4 w-4" />
                      ) : (
                        <Sun className="h-4 w-4" />
                      )}
                    </ChromeIconButton>
                  </div>
                </div>

                {/* Browser Body: Optional Vertical Tab Rail + Chromium Viewport(s) */}
                <div className="flex min-h-0 flex-1 bg-[var(--kestrel-surface)]">
                  {tabLayout === 'vertical' && verticalAvailable ? (
                    <aside
                      aria-label="Vertical Tab Rail"
                      className={`flex shrink-0 flex-col border-r border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] transition-[width] duration-150 ${
                        verticalCollapsed ? 'w-14' : 'w-56'
                      }`}
                    >
                      <div className="flex items-center justify-between border-b border-[var(--kestrel-border)] px-2.5 py-2">
                        {!verticalCollapsed ? (
                          <span className="text-xs font-semibold text-[var(--kestrel-text-muted)]">
                            Open Tabs ({tabs.length})
                          </span>
                        ) : null}
                        <ChromeIconButton
                          label={verticalCollapsed ? 'Expand Tab Rail' : 'Collapse Tab Rail'}
                          onClick={() => setVerticalCollapsed((c) => !c)}
                        >
                          <PanelLeft className="h-3.5 w-3.5" />
                        </ChromeIconButton>
                      </div>

                      <div className="flex-1 space-y-1 overflow-y-auto p-2">
                        {tabs.map((t) => {
                          const isActive = t.id === activeTab.id;
                          return (
                            <div
                              key={t.id}
                              className={`flex items-center justify-between gap-1 px-2 py-1.5 text-xs ${
                                isActive
                                  ? 'kestrel-tab-active font-medium'
                                  : 'kestrel-tab-idle'
                              }`}
                            >
                              <button
                                type="button"
                                onClick={() => {
                                  setActiveTabId(t.id);
                                  setOmniboxDraft(null);
                                }}
                                className="flex min-w-0 flex-1 items-center gap-2 truncate text-left"
                              >
                                <span className="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded bg-[var(--kestrel-accent-soft)] text-[10px] font-semibold text-[var(--kestrel-accent)]">
                                  {t.title.charAt(0)}
                                </span>
                                {!verticalCollapsed ? (
                                  <span className="truncate">{t.title}</span>
                                ) : null}
                              </button>
                              {!verticalCollapsed ? (
                                <button
                                  type="button"
                                  aria-label={`Pin ${t.title}`}
                                  onClick={() => togglePinTab(t.id)}
                                  className={`p-0.5 ${
                                    t.pinned
                                      ? 'text-[var(--kestrel-accent)]'
                                      : 'text-[var(--kestrel-text-muted)] opacity-50 hover:opacity-100'
                                  }`}
                                >
                                  <Pin className="h-3 w-3" />
                                </button>
                              ) : null}
                            </div>
                          );
                        })}
                      </div>

                      <div className="border-t border-[var(--kestrel-border)] p-2">
                        <button
                          type="button"
                          onClick={() => createNewTab()}
                          className="flex w-full items-center justify-center gap-1.5 rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] py-1.5 text-xs font-medium text-[var(--kestrel-text)] hover:bg-[var(--kestrel-surface-hover)]"
                        >
                          <Plus className="h-3.5 w-3.5" />
                          {!verticalCollapsed ? <span>New Tab</span> : null}
                        </button>
                      </div>
                    </aside>
                  ) : null}

                  {/* Single or Dual Split Chromium Viewport */}
                  <div
                    className={`grid min-h-0 flex-1 overflow-hidden ${
                      splitTab ? 'grid-cols-1 divide-y md:grid-cols-2 md:divide-x md:divide-y-0' : 'grid-cols-1'
                    } divide-[var(--kestrel-border)]`}
                  >
                    <div className="min-h-0 overflow-y-auto bg-[var(--kestrel-canvas)]/45">
                      <BrowserPageContent
                        tab={activeTab}
                        modules={INITIAL_MODULES}
                        moduleStates={moduleStates}
                        alphaPhases={alphaPhases}
                        onToggleModule={handleToggleModule}
                        onDispatchCommand={handleDispatchCommand}
                        onNavigate={(url) => navigateTab(activeTab.id, url)}
                        onToggleAlphaPhase={(phaseId) =>
                          setAlphaPhases((prev) =>
                            prev.map((p) =>
                              p.id === phaseId ? { ...p, verified: !p.verified } : p
                            )
                          )
                        }
                        onVerifyAllAlpha={() =>
                          setAlphaPhases((prev) => prev.map((p) => ({ ...p, verified: true })))
                        }
                        onSimulateTrackerBlock={(tabId) =>
                          setTabs((prev) =>
                            prev.map((t) =>
                              t.id === tabId
                                ? { ...t, blockedTrackers: t.blockedTrackers + 1 }
                                : t
                            )
                          )
                        }
                      />
                    </div>

                    {splitTab ? (
                      <div className="min-h-0 overflow-y-auto bg-[var(--kestrel-canvas)]/30">
                        <div className="flex items-center justify-between border-b border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] px-4 py-2 text-xs">
                          <span className="truncate font-medium text-[var(--kestrel-text)]">
                            Split Pane · {splitTab.title}
                          </span>
                          <button
                            type="button"
                            onClick={() => setSplitTabId(null)}
                            className="text-[var(--kestrel-text-muted)] hover:text-[var(--kestrel-text)]"
                          >
                            Close Split
                          </button>
                        </div>
                        <BrowserPageContent
                          tab={splitTab}
                          modules={INITIAL_MODULES}
                          moduleStates={moduleStates}
                          alphaPhases={alphaPhases}
                          onToggleModule={handleToggleModule}
                          onDispatchCommand={handleDispatchCommand}
                          onNavigate={(url) => navigateTab(splitTab.id, url)}
                          onToggleAlphaPhase={(phaseId) =>
                            setAlphaPhases((prev) =>
                              prev.map((p) =>
                                p.id === phaseId ? { ...p, verified: !p.verified } : p
                              )
                            )
                          }
                          onVerifyAllAlpha={() =>
                            setAlphaPhases((prev) => prev.map((p) => ({ ...p, verified: true })))
                          }
                          onSimulateTrackerBlock={(tabId) =>
                            setTabs((prev) =>
                              prev.map((t) =>
                                t.id === tabId
                                  ? { ...t, blockedTrackers: t.blockedTrackers + 1 }
                                  : t
                              )
                            )
                          }
                        />
                      </div>
                    ) : null}
                  </div>
                </div>
              </motion.div>
            )}
          </div>

          {/* Minimal Windows Taskbar */}
          <footer className="relative z-10 flex h-11 items-center justify-between border-t border-[var(--kestrel-border)] bg-[var(--kestrel-surface)]/85 px-4 backdrop-blur-md">
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() =>
                  setWindowState((s) => (s === 'minimized' || s === 'closed' ? 'normal' : 'minimized'))
                }
                className="inline-flex h-8 items-center gap-2 rounded-md border border-[var(--kestrel-border)] bg-[var(--kestrel-surface)] px-3 text-xs font-medium text-[var(--kestrel-text)] hover:bg-[var(--kestrel-surface-hover)]"
              >
                <Square className="h-3.5 w-3.5 text-[var(--kestrel-accent)]" />
                <span>Kestrel Browser</span>
              </button>
            </div>

            <div className="flex items-center gap-3 text-xs text-[var(--kestrel-text-muted)]">
              <button
                type="button"
                onClick={() => setTheme((t) => (t === 'light' ? 'dark' : 'light'))}
                className="hover:text-[var(--kestrel-text)]"
              >
                {theme === 'light' ? 'Mica Light' : 'Obsidian Dark'}
              </button>
              <span aria-hidden="true">·</span>
              <span className="tabular-nums">v{PROJECT_META.version}</span>
            </div>
          </footer>
        </section>
      </main>

      <CommandPaletteModal
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        actions={paletteActions}
      />
    </div>
  );
}
