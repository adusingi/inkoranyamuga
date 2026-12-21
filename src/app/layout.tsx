import type { Metadata } from "next";
import { Cormorant_Garamond, Inconsolata } from "next/font/google";
import Script from "next/script";
import Link from "next/link";
import ThemeSwitcher from "@/components/ThemeSwitcher";
import { buildThemeStyles, DEFAULT_THEME_ID, THEME_STORAGE_KEY } from "@/lib/themes";
import { PRODUCT } from "@/lib/product";
import "./globals.css";

const displayFont = Cormorant_Garamond({
  subsets: ["latin"],
  weight: ["500", "600", "700"],
  variable: "--font-display",
});

const bodyFont = Inconsolata({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
  variable: "--font-mono",
});

export const metadata: Metadata = {
  title: "Inkoranyamuga y'ikoranabuhanga",
  description:
    "Unofficial, searchable edition of the Kinyarwanda IT terminology dictionary published by the Rwanda Cultural Heritage Academy (RCHA).",
};

const fontSizeInitScript = `
try {
  var fs = window.localStorage.getItem('font-size-level');
  if (fs === 'large' || fs === 'larger') {
    document.documentElement.setAttribute('data-font-size', fs);
  }
} catch (e) {}
`;

const themeInitScript = `
try {
  var storedTheme = window.localStorage.getItem('${THEME_STORAGE_KEY}');
  var theme = storedTheme || '${DEFAULT_THEME_ID}';
  document.documentElement.dataset.theme = theme;
} catch (e) {
  document.documentElement.dataset.theme = '${DEFAULT_THEME_ID}';
}
`;

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html
      lang="en"
      data-theme={DEFAULT_THEME_ID}
      suppressHydrationWarning
      className={`${displayFont.variable} ${bodyFont.variable} min-h-full`}
    >
      <head>
        <Script
          id="font-size-init"
          strategy="beforeInteractive"
          dangerouslySetInnerHTML={{ __html: fontSizeInitScript }}
        />
        <Script
          id="theme-init"
          strategy="beforeInteractive"
          dangerouslySetInnerHTML={{ __html: themeInitScript }}
        />
        <style dangerouslySetInnerHTML={{ __html: buildThemeStyles() }} />
      </head>
      <body className="min-h-full flex flex-col">

        {/* ── Navbar ─────────────────────────────────────────────────── */}
        <header
          className="fixed top-0 left-0 right-0 z-50 backdrop-blur-sm"
          style={{
            background: "color-mix(in srgb, var(--background) 92%, transparent)",
            borderBottom: "1px solid var(--line)",
          }}
        >
          <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div className="flex items-center justify-between h-14 gap-4">

              {/* Logo */}
              <Link href="/" className="flex items-center gap-2.5 flex-shrink-0 no-underline">
                <div
                  className="w-7 h-7 rounded-lg flex items-center justify-center"
                  style={{ background: "var(--accent)" }}
                >
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="14"
                    height="14"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="var(--background)"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
                    <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
                  </svg>
                </div>
                <span
                  className="font-display text-[17px] font-semibold hidden sm:inline"
                  style={{ color: "var(--foreground)" }}
                >
                  {PRODUCT.name}
                </span>
              </Link>

              {/* Language pairs + version */}
              <div className="hidden sm:flex items-center gap-2">
                <span
                  className="inline-flex items-center rounded-sm px-2 py-0.5 text-[10px] font-semibold tracking-wide"
                  style={{ background: "var(--accent-wash)", color: "var(--accent-strong)" }}
                >
                  English – Kinyarwanda
                </span>
                <span style={{ color: "var(--line-strong)", fontSize: "10px" }}>·</span>
                <span
                  className="inline-flex items-center rounded-sm px-2 py-0.5 text-[10px] font-semibold tracking-wide"
                  style={{ background: "var(--accent-wash)", color: "var(--accent-strong)" }}
                >
                  Français – Kinyarwanda
                </span>
                <span
                  className="text-[10px] ml-1"
                  style={{ color: "var(--muted-soft)" }}
                >
                  v{PRODUCT.version}
                </span>
              </div>

              {/* Nav links + theme trigger */}
              <div className="flex items-center gap-4">
                <nav className="hidden md:flex items-center gap-6">
                  <Link href="/api-docs" className="nav-link">API</Link>
                  <Link href="/about" className="nav-link">About</Link>
                  <Link href="/contact" className="nav-link">Contact</Link>
                  <Link
                    href="/get-api-key"
                    className="text-[11px] uppercase tracking-[0.1em] font-semibold px-3 py-1.5 transition-colors"
                    style={{ background: "var(--accent)", color: "var(--background)" }}
                  >
                    Get API Key
                  </Link>
                </nav>
                <ThemeSwitcher />
              </div>

            </div>
          </div>
        </header>

        {/* ── Page content ───────────────────────────────────────────── */}
        <div className="flex-1 flex flex-col pt-14">{children}</div>

        {/* ── Footer ─────────────────────────────────────────────────── */}
        <footer style={{ borderTop: "1px solid var(--line)" }}>
          <div className="max-w-3xl mx-auto w-full px-4 py-10">

            {/* Logo + nav row */}
            <div className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-6 mb-8">
              <div className="flex items-center gap-2.5">
                <div
                  className="w-7 h-7 rounded-lg flex items-center justify-center"
                  style={{ background: "var(--accent)" }}
                >
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="14"
                    height="14"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="var(--background)"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
                    <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
                  </svg>
                </div>
                <div>
                  <span
                    className="font-display text-[15px] font-semibold"
                    style={{ color: "var(--foreground)" }}
                  >
                    {PRODUCT.name}
                  </span>
                  <span
                    className="text-[10px] ml-2 uppercase tracking-widest"
                    style={{ color: "var(--muted-soft)" }}
                  >
                    {PRODUCT.type}
                  </span>
                </div>
              </div>

              <div className="flex gap-5">
                <Link href="/api-docs" className="footer-link">api</Link>
                <Link href="/about" className="footer-link">about</Link>
                <Link href="/contact" className="footer-link">contact</Link>
                <a
                  href="https://www.rwandaheritage.gov.rw/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="footer-link"
                >
                  RCHA
                </a>
                <a
                  href="https://academy.mobayilo.com"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="footer-link"
                >
                  Mobayilo Academy
                </a>
              </div>
            </div>

            {/* Attribution + ThemeSwitcher */}
            <div
              className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4 pt-6"
              style={{ borderTop: "1px solid var(--line)" }}
            >
              <p className="text-[11px] leading-relaxed" style={{ color: "var(--muted-soft)" }}>
                Data published by{" "}
                <a
                  href="https://www.rwandaheritage.gov.rw/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="footer-link"
                  style={{ fontSize: "inherit", letterSpacing: "inherit", textTransform: "none" }}
                >
                  Rwanda Cultural Heritage Academy
                </a>{" "}
                (2026). Independent project, not affiliated with RCHA. Built by{" "}
                <a
                  href="https://academy.mobayilo.com"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="footer-link"
                  style={{ fontSize: "inherit", letterSpacing: "inherit", textTransform: "none" }}
                >
                  Mobayilo Academy
                </a>
                .
              </p>
              <ThemeSwitcher />
            </div>

          </div>
        </footer>
      </body>
    </html>
  );
}
