'use client';

import React, { useEffect, useState } from 'react';
import { Command, X } from 'lucide-react';

export interface PaletteAction {
  id: string;
  label: string;
  shortcut: string;
  run: () => void;
}

interface CommandPaletteModalProps {
  open: boolean;
  onClose: () => void;
  actions: PaletteAction[];
}

export function CommandPaletteModal({ open, onClose, actions }: CommandPaletteModalProps) {
  const [query, setQuery] = useState('');

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  const filtered = actions.filter((a) =>
    a.label.toLowerCase().includes(query.trim().toLowerCase())
  );

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Command Launcher"
      className="fixed inset-0 z-50 flex items-start justify-center bg-slate-950/40 px-4 pt-24 backdrop-blur-[2px]"
      onClick={onClose}
    >
      <div
        className="w-full max-w-lg overflow-hidden rounded-xl border border-[var(--kestrel-border-strong)] bg-[var(--kestrel-surface)] shadow-xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-3 border-b border-[var(--kestrel-border)] px-4 py-3">
          <Command className="h-4 w-4 shrink-0 text-[var(--kestrel-text-muted)]" />
          <input
            autoFocus
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Run a registered browser command..."
            className="w-full bg-transparent text-sm text-[var(--kestrel-text)] outline-none placeholder:text-[var(--kestrel-text-muted)]"
          />
          <button
            type="button"
            aria-label="Close Command Launcher"
            onClick={onClose}
            className="rounded p-1 text-[var(--kestrel-text-muted)] hover:bg-[var(--kestrel-surface-hover)] hover:text-[var(--kestrel-text)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="max-h-72 divide-y divide-[var(--kestrel-border)] overflow-y-auto">
          {filtered.length === 0 ? (
            <div className="px-4 py-6 text-center text-xs text-[var(--kestrel-text-muted)]">
              No matching commands found.
            </div>
          ) : (
            filtered.map((action) => (
              <button
                key={action.id}
                type="button"
                onClick={() => {
                  action.run();
                  setQuery('');
                  onClose();
                }}
                className="flex w-full items-center justify-between px-4 py-3 text-left text-sm text-[var(--kestrel-text)] transition-colors hover:bg-[var(--kestrel-surface-hover)]"
              >
                <span>{action.label}</span>
                <kbd className="rounded border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] px-2 py-0.5 font-mono text-[11px] text-[var(--kestrel-text-muted)]">
                  {action.shortcut}
                </kbd>
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
