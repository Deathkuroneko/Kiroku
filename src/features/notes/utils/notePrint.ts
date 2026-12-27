import type { Tag } from "@/types/core";
import type { NoteAttachmentDto } from "@/types/notes";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { NOTE_IMG_SCHEME, renderNoteMarkdown } from "@/features/notes/utils/markdownRender";
import { slugifyNoteFilename } from "@/features/notes/utils/noteExport";

const PRINT_SHEET_ID = "kiroku-print-sheet";
const IMAGE_LOAD_TIMEOUT_MS = 3500;

export interface PrintNotePayload {
  title: string;
  content: string;
  contextLabel?: string | null;
  updatedAt?: string | null;
  tags?: Tag[];
  attachments?: NoteAttachmentDto[];
}

function removeExistingPrintSheet() {
  const existing = document.getElementById(PRINT_SHEET_ID);
  if (existing) {
    existing.remove();
  }
}

function formatPrintDate(raw?: string | null): string | null {
  if (!raw) return null;
  const date = new Date(raw);
  if (Number.isNaN(date.getTime())) return null;
  return date.toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function isAttachmentEmbedded(content: string, att: NoteAttachmentDto): boolean {
  const normalizedPath = att.file_path.replace(/\\/g, "/").replace(/^\/+/, "");
  return (
    content.includes(`${NOTE_IMG_SCHEME}${normalizedPath}`) ||
    content.includes(`(${normalizedPath})`)
  );
}

async function waitForImages(container: HTMLElement): Promise<void> {
  const imgs = Array.from(container.querySelectorAll("img"));
  if (imgs.length === 0) return;

  for (const img of imgs) {
    img.loading = "eager";
    img.decoding = "sync";
  }

  const allLoaded = Promise.all(
    imgs.map((img) => {
      if (img.complete) return Promise.resolve();
      return new Promise<void>((resolve) => {
        const done = () => {
          img.removeEventListener("load", done);
          img.removeEventListener("error", done);
          resolve();
        };
        img.addEventListener("load", done, { once: true });
        img.addEventListener("error", done, { once: true });
      });
    }),
  );

  const timeout = new Promise<void>((resolve) => {
    window.setTimeout(resolve, IMAGE_LOAD_TIMEOUT_MS);
  });

  await Promise.race([allLoaded, timeout]);
}

/**
 * Mounts a clean light-mode printable document sheet (`#kiroku-print-sheet`),
 * waits for AVIF/embedded images to load, triggers native `window.print()`
 * (Print / Save as PDF), and cleans up automatically on `afterprint`.
 */
export async function printNoteAsPdf(payload: PrintNotePayload): Promise<void> {
  removeExistingPrintSheet();

  const { ensureBaseDir, resolveAssetUrl } = useAssetUrl();
  await ensureBaseDir();

  const sheet = document.createElement("div");
  sheet.id = PRINT_SHEET_ID;

  // Header block (Title + Metadata + Tags)
  const header = document.createElement("header");
  header.className = "kiroku-print-header";

  const titleEl = document.createElement("h1");
  titleEl.className = "kiroku-print-title";
  titleEl.textContent = payload.title.trim() || "Nota sin título";
  header.appendChild(titleEl);

  const metaParts: string[] = [];
  if (payload.contextLabel?.trim()) {
    metaParts.push(payload.contextLabel.trim());
  }
  const formattedDate = formatPrintDate(payload.updatedAt);
  if (formattedDate) {
    metaParts.push(`Actualizada: ${formattedDate}`);
  }

  if (metaParts.length > 0) {
    const metaEl = document.createElement("p");
    metaEl.className = "kiroku-print-meta";
    metaEl.textContent = metaParts.join(" · ");
    header.appendChild(metaEl);
  }

  const tags = payload.tags ?? [];
  if (tags.length > 0) {
    const tagsRow = document.createElement("div");
    tagsRow.className = "kiroku-print-tags";
    for (const tag of tags) {
      const chip = document.createElement("span");
      chip.className = "kiroku-print-tag";
      chip.textContent = tag.name_en ? `${tag.name_es} (${tag.name_en})` : tag.name_es;
      tagsRow.appendChild(chip);
    }
    header.appendChild(tagsRow);
  }

  sheet.appendChild(header);

  // Rendered Markdown body (sanitized by DOMPurify inside renderNoteMarkdown)
  const bodyEl = document.createElement("article");
  bodyEl.className = "kiroku-print-prose";
  const renderedHtml = renderNoteMarkdown(payload.content, resolveAssetUrl);
  if (renderedHtml) {
    bodyEl.innerHTML = renderedHtml;
  } else {
    const emptyEl = document.createElement("p");
    emptyEl.className = "kiroku-print-empty";
    emptyEl.textContent = "(Sin contenido)";
    bodyEl.appendChild(emptyEl);
  }
  sheet.appendChild(bodyEl);

  // Unembedded attachments section
  const unembedded = (payload.attachments ?? []).filter(
    (att) => !isAttachmentEmbedded(payload.content, att),
  );
  if (unembedded.length > 0) {
    const attSection = document.createElement("section");
    attSection.className = "kiroku-print-attachments";

    const heading = document.createElement("h2");
    heading.className = "kiroku-print-attachments-title";
    heading.textContent = "Imágenes adjuntas";
    attSection.appendChild(heading);

    const grid = document.createElement("div");
    grid.className = "kiroku-print-attachments-grid";

    unembedded.forEach((att, idx) => {
      const url = resolveAssetUrl(att.file_path);
      if (!url) return;
      const figure = document.createElement("figure");
      figure.className = "kiroku-print-attachment";

      const img = document.createElement("img");
      img.src = url;
      img.alt = `Imagen adjunta ${idx + 1}`;
      img.loading = "eager";
      figure.appendChild(img);

      grid.appendChild(figure);
    });

    if (grid.childElementCount > 0) {
      attSection.appendChild(grid);
      sheet.appendChild(attSection);
    }
  }

  document.body.appendChild(sheet);

  await waitForImages(sheet);
  await new Promise<void>((resolve) =>
    window.requestAnimationFrame(() => window.requestAnimationFrame(() => resolve())),
  );

  const previousDocTitle = document.title;
  document.title = slugifyNoteFilename(payload.title);

  const cleanup = () => {
    document.title = previousDocTitle;
    removeExistingPrintSheet();
  };

  window.addEventListener("afterprint", cleanup, { once: true });
  window.print();
}
