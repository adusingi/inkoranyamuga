import type { ReactNode } from "react";
import { LanguagePanel, type LangSample, type ResponseSample } from "./LanguagePanel";

type Param = {
  name: string;
  type: string;
  required?: boolean;
  defaultValue?: string;
  description: ReactNode;
};

export function Endpoint({
  title,
  method,
  path,
  url,
  description,
  pathParams,
  queryParams,
  headers,
  samples,
  responses,
  children,
}: {
  title: string;
  method: string;
  path: string;
  url: string;
  description: ReactNode;
  pathParams?: Param[];
  queryParams?: Param[];
  headers?: Param[];
  samples: LangSample[];
  responses: ResponseSample[];
  children?: ReactNode;
}) {
  return (
    <div className="grid grid-cols-1 xl:grid-cols-[1fr_440px] gap-10 px-5 sm:px-10 py-8 pb-24 max-w-[1280px] mx-auto">
      {/* Middle column */}
      <div className="min-w-0">
        {/* Breadcrumb */}
        <p
          className="text-[10px] uppercase tracking-[0.18em] mb-3"
          style={{ color: "var(--muted-soft)" }}
        >
          Reference
        </p>

        <h1
          className="font-display font-[700] leading-[1.05] tracking-tight mb-3"
          style={{
            fontSize: "clamp(1.8rem, 4vw, 2.4rem)",
            color: "var(--foreground)",
          }}
        >
          {title}
        </h1>

        <div className="flex items-center gap-3 mb-6">
          <Method method={method} />
          <code className="text-[12px]" style={{ color: "var(--muted)" }}>
            {path}
          </code>
        </div>

        <div
          className="text-[13px] leading-relaxed space-y-3 mb-8"
          style={{ color: "var(--muted)" }}
        >
          {description}
        </div>

        {pathParams && pathParams.length > 0 && (
          <ParamSection title="Path Parameters" params={pathParams} />
        )}
        {queryParams && queryParams.length > 0 && (
          <ParamSection title="Query Parameters" params={queryParams} />
        )}
        {headers && headers.length > 0 && (
          <ParamSection title="Headers" params={headers} />
        )}

        {children}

        <ResponseTable />
      </div>

      {/* Right sticky language/response panel */}
      <div className="xl:sticky xl:top-20 xl:self-start xl:max-h-[calc(100vh-90px)] xl:overflow-y-auto">
        <LanguagePanel
          method={method}
          url={url}
          samples={samples}
          responses={responses}
        />
      </div>
    </div>
  );
}

function Method({ method }: { method: string }) {
  const colors: Record<string, string> = {
    GET: "#22C55E",
    POST: "#F59E0B",
    PUT: "#3B82F6",
    DELETE: "#EF4444",
  };
  return (
    <span
      className="text-[10px] font-semibold px-2 py-0.5 rounded uppercase tracking-wider"
      style={{
        background: colors[method] ?? "var(--accent)",
        color: "#0F172A",
      }}
    >
      {method}
    </span>
  );
}

function ParamSection({ title, params }: { title: string; params: Param[] }) {
  return (
    <section className="mb-10">
      <h2
        className="font-display font-[600] tracking-tight mb-4 pb-2"
        style={{
          fontSize: "1.1rem",
          color: "var(--foreground)",
          borderBottom: "1px solid var(--line)",
        }}
      >
        {title}
      </h2>
      <ul className="space-y-4">
        {params.map((p) => (
          <li
            key={p.name}
            className="grid grid-cols-1 sm:grid-cols-[200px_1fr] gap-2 sm:gap-6"
          >
            <div>
              <code
                className="text-[12.5px] font-semibold"
                style={{ color: "var(--accent-strong)" }}
              >
                {p.name}
              </code>
              <div className="flex items-center gap-1.5 mt-1">
                <span
                  className="text-[10px] uppercase tracking-wider"
                  style={{ color: "var(--muted-soft)" }}
                >
                  {p.type}
                </span>
                {p.required && (
                  <span
                    className="text-[9px] uppercase tracking-wider font-semibold px-1.5 py-0.5 rounded"
                    style={{
                      background: "rgba(239, 68, 68, 0.15)",
                      color: "#EF4444",
                    }}
                  >
                    required
                  </span>
                )}
                {p.defaultValue && (
                  <span
                    className="text-[10px]"
                    style={{ color: "var(--muted-soft)" }}
                  >
                    default: <code>{p.defaultValue}</code>
                  </span>
                )}
              </div>
            </div>
            <div
              className="text-[12.5px] leading-relaxed"
              style={{ color: "var(--muted)" }}
            >
              {p.description}
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}

function ResponseTable() {
  const rows: [string, string, string][] = [
    ["200", "OK", "Successful response"],
    ["401", "Unauthorized", "Missing, invalid, or revoked API key"],
    ["404", "Not Found", "Resource does not exist"],
    ["429", "Too Many Requests", "Rate limit exceeded"],
    ["500", "Server Error", "Unexpected server-side error"],
  ];
  return (
    <section className="mb-10">
      <h2
        className="font-display font-[600] tracking-tight mb-4 pb-2"
        style={{
          fontSize: "1.1rem",
          color: "var(--foreground)",
          borderBottom: "1px solid var(--line)",
        }}
      >
        Responses
      </h2>
      <div
        className="overflow-x-auto rounded"
        style={{ border: "1px solid var(--line)" }}
      >
        <table className="w-full text-[12px] border-collapse">
          <thead>
            <tr style={{ background: "var(--panel-soft)" }}>
              {["Status", "Code", "Description"].map((h) => (
                <th
                  key={h}
                  className="text-left px-4 py-2.5 text-[10px] uppercase tracking-[0.14em] font-medium"
                  style={{
                    color: "var(--muted-soft)",
                    borderBottom: "1px solid var(--line)",
                  }}
                >
                  {h}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((r, i) => (
              <tr
                key={r[0]}
                style={{ borderTop: i > 0 ? "1px solid var(--line)" : undefined }}
              >
                <td className="px-4 py-2.5">
                  <span
                    style={{
                      color: r[0].startsWith("2") ? "#22C55E" : "#EF4444",
                      fontWeight: 600,
                    }}
                  >
                    {r[0]}
                  </span>
                </td>
                <td className="px-4 py-2.5" style={{ color: "var(--muted)" }}>
                  <code>{r[1]}</code>
                </td>
                <td className="px-4 py-2.5" style={{ color: "var(--muted)" }}>
                  {r[2]}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
