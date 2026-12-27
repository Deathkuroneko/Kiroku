import { Marked, Renderer, type Tokens } from "marked";
import DOMPurify from "dompurify";
import { highlightCodeSafe } from "@/features/tech/utils/highlightCode";

export const NOTE_IMG_SCHEME = "kiroku-note-img://";

function escapeAttr(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/"/g, "&quot;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function resolveNoteImageSrc(
  rawHref: string,
  resolveAssetUrl: (rel?: string | null) => string | null,
): { resolved: string; rawRel: string | null } {
  const trimmed = rawHref.trim();
  if (trimmed.startsWith(NOTE_IMG_SCHEME)) {
    const rel = trimmed.slice(NOTE_IMG_SCHEME.length).replace(/^\/+/, "");
    return {
      resolved: resolveAssetUrl(rel) ?? "",
      rawRel: rel,
    };
  }
  if (trimmed.startsWith("attachments/")) {
    return {
      resolved: resolveAssetUrl(trimmed) ?? "",
      rawRel: trimmed,
    };
  }
  return { resolved: trimmed, rawRel: null };
}

/**
 * Renders Markdown safely to sanitized HTML with:
 * - Offline syntax highlighting via `highlight.js`
 * - Local AVIF image resolution (`kiroku-note-img://...` or `attachments/...`)
 * - Interactive checklist indices (`data-checklist-idx`)
 */
export function renderNoteMarkdown(
  markdown: string,
  resolveAssetUrl: (rel?: string | null) => string | null,
): string {
  if (!markdown.trim()) return "";

  let checklistIndex = 0;
  const renderer = new Renderer();

  renderer.code = ({ text, lang }: Tokens.Code) => {
    const { html, detectedLanguage } = highlightCodeSafe(text, lang);
    const label = escapeAttr(detectedLanguage || "texto");
    return `<div class="note-code-block my-3 overflow-hidden rounded-lg border border-surface-200 dark:border-surface-800"><div class="flex items-center justify-between border-b border-surface-200 bg-surface-100 px-3 py-1 text-[10px] font-semibold uppercase tracking-wide text-surface-500 dark:border-surface-800 dark:bg-surface-900 dark:text-surface-400"><span>${label}</span></div><pre class="hljs m-0 overflow-x-auto p-3 text-xs leading-relaxed"><code>${html}</code></pre></div>`;
  };

  renderer.image = ({ href, title, text }: Tokens.Image) => {
    const { resolved } = resolveNoteImageSrc(href ?? "", resolveAssetUrl);
    if (!resolved) {
      return `<span class="inline-flex items-center rounded border border-surface-300 px-2 py-0.5 text-xs text-surface-400 dark:border-surface-700">[Imagen: ${escapeAttr(text || "adjunto")}]</span>`;
    }
    const safeSrc = escapeAttr(resolved);
    const safeAlt = escapeAttr(text || "Imagen adjunta");
    const safeTitle = title ? ` title="${escapeAttr(title)}"` : "";
    return `<img src="${safeSrc}" alt="${safeAlt}"${safeTitle} data-note-img-src="${safeSrc}" data-note-img-alt="${safeAlt}" class="note-md-img my-2 max-h-96 max-w-full cursor-zoom-in rounded-lg border border-surface-200 object-contain shadow-xs transition-opacity hover:opacity-90 dark:border-surface-800" loading="lazy" />`;
  };

  renderer.checkbox = ({ checked }: Tokens.Checkbox) => {
    const idx = checklistIndex++;
    const checkedAttr = checked ? " checked" : "";
    return `<input type="checkbox" data-checklist-idx="${idx}" class="note-md-checkbox mr-2 h-3.5 w-3.5 cursor-pointer accent-primary-500 align-middle"${checkedAttr} />`;
  };

  renderer.link = ({ href, title, tokens }: Tokens.Link) => {
    const inner = renderer.parser.parseInline(tokens);
    const safeHref = escapeAttr(href ?? "#");
    const titleAttr = title ? ` title="${escapeAttr(title)}"` : "";
    return `<a href="${safeHref}"${titleAttr} data-note-external-href="${safeHref}" class="text-primary-600 underline decoration-primary-500/40 underline-offset-2 hover:text-primary-500 dark:text-primary-300" rel="noopener noreferrer">${inner}</a>`;
  };

  const instance = new Marked({
    gfm: true,
    breaks: true,
    renderer,
  });

  const rawHtml = instance.parse(markdown) as string;

  return DOMPurify.sanitize(rawHtml, {
    ALLOWED_URI_REGEXP: /^(?:(?:https?|asset|mailto|blob):|data:image\/)/i,
    ADD_ATTR: [
      "data-checklist-idx",
      "data-note-img-src",
      "data-note-img-alt",
      "data-note-external-href",
      "checked",
      "type",
      "target",
      "rel",
    ],
  });
}
