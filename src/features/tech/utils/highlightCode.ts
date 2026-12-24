import hljs from "highlight.js/lib/common";
import dockerfile from "highlight.js/lib/languages/dockerfile";
import nginx from "highlight.js/lib/languages/nginx";
import powershell from "highlight.js/lib/languages/powershell";
import "highlight.js/styles/github-dark-dimmed.css";

hljs.registerLanguage("dockerfile", dockerfile);
hljs.registerLanguage("nginx", nginx);
hljs.registerLanguage("powershell", powershell);

export const COMMON_CODE_LANGUAGES: string[] = [
  "bash",
  "powershell",
  "sql",
  "rust",
  "typescript",
  "javascript",
  "python",
  "java",
  "csharp",
  "cpp",
  "go",
  "yaml",
  "json",
  "toml",
  "dockerfile",
  "nginx",
  "xml",
  "html",
  "css",
  "markdown",
  "ini",
  "plaintext",
];

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export interface HighlightResult {
  html: string;
  detectedLanguage: string;
  lineCount: number;
}

/**
 * Highlights code synchronously offline via highlight.js/lib/common + DevOps extras
 * (no WASM / CSP issues). Falls back cleanly to escaped HTML.
 */
export function highlightCodeSafe(
  code: string,
  declaredLanguage?: string | null,
): HighlightResult {
  const normalized = code.replace(/\r\n/g, "\n");
  const lineCount = Math.max(1, normalized.split("\n").length);
  const lang = declaredLanguage?.trim().toLowerCase() ?? "";

  if (!normalized.trim()) {
    return { html: "", detectedLanguage: lang || "plaintext", lineCount };
  }

  try {
    const resolvedLang = lang === "toml" ? "ini" : lang;
    if (resolvedLang && resolvedLang !== "auto" && hljs.getLanguage(resolvedLang)) {
      const res = hljs.highlight(normalized, { language: resolvedLang, ignoreIllegals: true });
      return {
        html: res.value,
        detectedLanguage: lang,
        lineCount,
      };
    }

    if (lang === "plaintext" || lang === "text") {
      return { html: escapeHtml(normalized), detectedLanguage: "plaintext", lineCount };
    }

    const auto = hljs.highlightAuto(normalized);
    return {
      html: auto.value,
      detectedLanguage: auto.language ?? "plaintext",
      lineCount,
    };
  } catch {
    return {
      html: escapeHtml(normalized),
      detectedLanguage: lang || "plaintext",
      lineCount,
    };
  }
}
