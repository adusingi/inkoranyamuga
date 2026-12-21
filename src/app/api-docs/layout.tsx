import type { Metadata } from "next";
import { Sidebar } from "./_components/Sidebar";

export const metadata: Metadata = {
  title: "API Reference — Inkoranyamuga",
  description:
    "REST API documentation for the Inkoranyamuga Kinyarwanda IT dictionary. Browse 1,356 trilingual terms programmatically.",
};

export default function ApiDocsLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <div className="flex min-h-screen" style={{ color: "var(--foreground)" }}>
      <Sidebar />
      <div className="flex-1 min-w-0">{children}</div>
    </div>
  );
}
