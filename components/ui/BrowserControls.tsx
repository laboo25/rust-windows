'use client';

import React from 'react';

interface IconButtonProps {
  label: string;
  onClick: () => void;
  active?: boolean;
  disabled?: boolean;
  className?: string;
  children: React.ReactNode;
}

export function ChromeIconButton({
  label,
  onClick,
  active = false,
  disabled = false,
  className = '',
  children,
}: IconButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={onClick}
      className={`inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-md text-sm transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-sky-600 disabled:pointer-events-none disabled:opacity-35 ${
        active
          ? 'bg-[var(--kestrel-accent-soft)] text-[var(--kestrel-accent)]'
          : 'text-[var(--kestrel-text-muted)] hover:bg-[var(--kestrel-surface-hover)] hover:text-[var(--kestrel-text)]'
      } ${className}`}
    >
      {children}
    </button>
  );
}

interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

interface SegmentedControlProps<T extends string> {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (value: T) => void;
  ariaLabel: string;
}

export function SegmentedControl<T extends string>({
  options,
  value,
  onChange,
  ariaLabel,
}: SegmentedControlProps<T>) {
  return (
    <div
      role="group"
      aria-label={ariaLabel}
      className="inline-flex items-center gap-1 rounded-lg border border-[var(--kestrel-border)] bg-[var(--kestrel-surface-elevated)] p-1"
    >
      {options.map((opt) => {
        const isActive = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`whitespace-nowrap shrink-0 rounded-md px-3 py-1.5 text-xs font-medium transition-colors duration-150 ${
              isActive
                ? 'bg-[var(--kestrel-surface)] text-[var(--kestrel-text)] shadow-xs'
                : 'text-[var(--kestrel-text-muted)] hover:text-[var(--kestrel-text)]'
            }`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

interface SectionHeadingProps {
  title: string;
  subtitle?: string;
  action?: React.ReactNode;
}

export function SectionHeading({ title, subtitle, action }: SectionHeadingProps) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-4 border-b border-[var(--kestrel-border)] pb-4">
      <div>
        <h2 className="text-lg font-semibold tracking-tight text-[var(--kestrel-text)]">
          {title}
        </h2>
        {subtitle ? (
          <p className="mt-1 text-sm text-[var(--kestrel-text-muted)]">{subtitle}</p>
        ) : null}
      </div>
      {action ? <div className="shrink-0">{action}</div> : null}
    </div>
  );
}
