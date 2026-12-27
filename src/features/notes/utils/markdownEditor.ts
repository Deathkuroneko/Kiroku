export type MarkdownFormatAction =
  | "h1"
  | "h2"
  | "bold"
  | "italic"
  | "ul"
  | "ol"
  | "checklist"
  | "code";

export interface TextEditResult {
  nextContent: string;
  selStart: number;
  selEnd: number;
}

export function insertAtCursor(
  textarea: HTMLTextAreaElement | null,
  content: string,
  snippet: string,
): TextEditResult {
  const start = textarea ? textarea.selectionStart : content.length;
  const end = textarea ? textarea.selectionEnd : content.length;
  const nextContent = content.slice(0, start) + snippet + content.slice(end);
  const pos = start + snippet.length;
  return { nextContent, selStart: pos, selEnd: pos };
}

function prefixSelectedLines(
  content: string,
  start: number,
  end: number,
  prefixFn: (idx: number) => string,
): TextEditResult {
  const lineStart = content.lastIndexOf("\n", Math.max(0, start - 1)) + 1;
  const lineEndIdx = content.indexOf("\n", end);
  const lineEnd = lineEndIdx === -1 ? content.length : lineEndIdx;
  const block = content.slice(lineStart, lineEnd);
  const lines = block.split("\n");
  const prefixed = lines.map((line, idx) => `${prefixFn(idx)}${line}`).join("\n");
  const nextContent = content.slice(0, lineStart) + prefixed + content.slice(lineEnd);
  return {
    nextContent,
    selStart: lineStart,
    selEnd: lineStart + prefixed.length,
  };
}

export function applyMarkdownFormat(
  textarea: HTMLTextAreaElement | null,
  content: string,
  action: MarkdownFormatAction,
): TextEditResult {
  const start = textarea ? textarea.selectionStart : content.length;
  const end = textarea ? textarea.selectionEnd : content.length;
  const selected = content.slice(start, end);

  switch (action) {
    case "h1":
      return prefixSelectedLines(content, start, end, () => "# ");
    case "h2":
      return prefixSelectedLines(content, start, end, () => "## ");
    case "ul":
      return prefixSelectedLines(content, start, end, () => "- ");
    case "ol":
      return prefixSelectedLines(content, start, end, (idx) => `${idx + 1}. `);
    case "checklist": {
      if (start === end) {
        const lineStart = content.lastIndexOf("\n", Math.max(0, start - 1)) + 1;
        const lineEndIdx = content.indexOf("\n", start);
        const lineEnd = lineEndIdx === -1 ? content.length : lineEndIdx;
        if (content.slice(lineStart, lineEnd).trim().length === 0) {
          const item = "- [ ] Tarea";
          const nextContent = content.slice(0, lineStart) + item + content.slice(lineEnd);
          return {
            nextContent,
            selStart: lineStart + 6,
            selEnd: lineStart + item.length,
          };
        }
      }
      return prefixSelectedLines(content, start, end, () => "- [ ] ");
    }
    case "bold": {
      const inner = selected || "texto en negrita";
      const wrapped = `**${inner}**`;
      const nextContent = content.slice(0, start) + wrapped + content.slice(end);
      return {
        nextContent,
        selStart: start + 2,
        selEnd: start + 2 + inner.length,
      };
    }
    case "italic": {
      const inner = selected || "texto en cursiva";
      const wrapped = `*${inner}*`;
      const nextContent = content.slice(0, start) + wrapped + content.slice(end);
      return {
        nextContent,
        selStart: start + 1,
        selEnd: start + 1 + inner.length,
      };
    }
    case "code": {
      const inner = selected || "código aquí";
      const needsLeadingNl = start > 0 && content[start - 1] !== "\n";
      const prefix = `${needsLeadingNl ? "\n" : ""}\`\`\`\n`;
      const suffix = "\n```\n";
      const nextContent = content.slice(0, start) + prefix + inner + suffix + content.slice(end);
      const innerStart = start + prefix.length;
      return {
        nextContent,
        selStart: innerStart,
        selEnd: innerStart + inner.length,
      };
    }
  }
}

const CHECKLIST_RE = /^(\s*[-*+]\s+\[)([ xX])(\]\s*.*)$/;

/**
 * Toggles the N-th Markdown checklist item (`- [ ]` <-> `- [x]`) outside fenced code blocks.
 */
export function toggleChecklistItemAtIndex(content: string, targetIndex: number): string {
  const lines = content.split("\n");
  let inCodeFence = false;
  let seen = 0;

  for (let i = 0; i < lines.length; i++) {
    const trimmed = lines[i].trim();
    if (trimmed.startsWith("```")) {
      inCodeFence = !inCodeFence;
      continue;
    }
    if (inCodeFence) continue;

    const match = lines[i].match(CHECKLIST_RE);
    if (match) {
      if (seen === targetIndex) {
        const nextMark = match[2] === " " ? "x" : " ";
        lines[i] = `${match[1]}${nextMark}${match[3]}`;
        break;
      }
      seen++;
    }
  }

  return lines.join("\n");
}
