import { save } from "@tauri-apps/plugin-dialog";
import type { ToastServiceMethods } from "primevue/toastservice";

import { exportNoteText, exportNoteZip, isTauriRuntime } from "@/api";

export type NoteExportFormat = "txt" | "md" | "zip";

export function slugifyNoteFilename(title: string): string {
  const normalized = title
    .trim()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 64);
  return normalized || "nota";
}

/**
 * Replaces internal `![...](kiroku-note-img://...)` tokens with clean `[Imagen N]`
 * markers when copying note text to the clipboard.
 */
export function buildCleanCopyText(title: string, content: string): string {
  let counter = 0;
  const seen = new Map<string, number>();
  const cleanBody = content.replace(
    /!\[[^\]]*\]\((kiroku-note-img:\/\/[^)]+|attachments\/[^)]+)\)/g,
    (_full, rawTarget: string) => {
      const key = rawTarget.trim();
      let num = seen.get(key);
      if (!num) {
        num = ++counter;
        seen.set(key, num);
      }
      return `[Imagen ${num}]`;
    },
  );
  return title.trim() ? `${title.trim()}\n\n${cleanBody}` : cleanBody;
}

export async function runNoteExportDialog(
  noteId: string,
  title: string,
  format: NoteExportFormat,
  toast: ToastServiceMethods,
): Promise<void> {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "La exportación a disco requiere la app de escritorio.",
      life: 3000,
    });
    return;
  }

  const slug = slugifyNoteFilename(title);
  const filterMap: Record<NoteExportFormat, { name: string; extensions: string[] }> = {
    txt: { name: "Texto plano", extensions: ["txt"] },
    md: { name: "Markdown", extensions: ["md"] },
    zip: { name: "Paquete ZIP con imágenes", extensions: ["zip"] },
  };

  const targetPath = await save({
    defaultPath: `${slug}.${format}`,
    filters: [filterMap[format]],
    title: `Exportar nota como .${format}`,
  });
  if (!targetPath) return;

  try {
    if (format === "zip") {
      const imagesCount = await exportNoteZip(noteId, targetPath);
      toast.add({
        severity: "success",
        summary: "Nota exportada (.zip)",
        detail: `Incluye .txt, .md y ${imagesCount} imagen(es) AVIF.`,
        life: 3500,
      });
    } else {
      await exportNoteText(noteId, targetPath, format);
      toast.add({
        severity: "success",
        summary: `Nota exportada (.${format})`,
        detail: `${slug}.${format}`,
        life: 2800,
      });
    }
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error exportando nota",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}
