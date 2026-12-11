import type { Metadata } from 'next';
import { Plus_Jakarta_Sans, DM_Sans, JetBrains_Mono } from 'next/font/google';
import './globals.css';

const plusJakarta = Plus_Jakarta_Sans({
  subsets: ['latin'],
  weight: ['500', '600', '700'],
  variable: '--font-plus-jakarta',
});

const dmSans = DM_Sans({
  subsets: ['latin'],
  weight: ['400', '500', '600', '700'],
  variable: '--font-dm-sans',
});

const jetbrainsMono = JetBrains_Mono({
  subsets: ['latin'],
  weight: ['400', '500'],
  variable: '--font-jetbrains-mono',
});

export const metadata: Metadata = {
  title: 'Kestrel Browser · 0.1.0-alpha.5 — Windows Rust Chromium Simulator',
  description:
    'Interactive preview simulator for the Rust Windows Chromium browser in browser/ (v0.1.0-alpha.5).',
  openGraph: {
    title: 'Kestrel Browser · 0.1.0-alpha.5 — Windows Rust Chromium Simulator',
    description:
      'Interactive preview simulator for the Rust Windows Chromium browser in browser/.',
    type: 'website',
  },
  twitter: {
    card: 'summary_large_image',
    title: 'Kestrel Browser · 0.1.0-alpha.5 — Windows Rust Chromium Simulator',
    description:
      'Interactive preview simulator for the Rust Windows Chromium browser in browser/.',
  },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html
      lang="en"
      className={`${plusJakarta.variable} ${dmSans.variable} ${jetbrainsMono.variable}`}
      suppressHydrationWarning
    >
      <body suppressHydrationWarning>{children}</body>
    </html>
  );
}
