import type { SearchModule } from "@/types/search";

export interface TagPreviewItem {
  name: string;
  color?: string;
}

export function parseTagsPreview(raw?: string | null): TagPreviewItem[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(
        (item): item is { name: string; color?: string } =>
          typeof item === "object" &&
          item !== null &&
          typeof (item as { name?: unknown }).name === "string",
      )
      .map((item) => ({
        name: item.name,
        color: typeof item.color === "string" ? item.color : "blue",
      }));
  } catch {
    return [];
  }
}

export function getModuleBadgeMeta(module: SearchModule): {
  label: string;
  badgeClass: string;
} {
  switch (module) {
    case "tech":
      return {
        label: "Tech",
        badgeClass:
          "border-sky-500/30 bg-sky-500/12 text-sky-700 dark:border-sky-400/30 dark:bg-sky-400/15 dark:text-sky-300",
      };
    case "media":
      return {
        label: "Media",
        badgeClass:
          "border-violet-500/30 bg-violet-500/12 text-violet-700 dark:border-violet-400/30 dark:bg-violet-400/15 dark:text-violet-300",
      };
    case "vault":
      return {
        label: "Vault",
        badgeClass:
          "border-amber-500/35 bg-amber-500/15 text-amber-800 dark:border-amber-400/30 dark:bg-amber-400/15 dark:text-amber-300",
      };
    case "links":
      return {
        label: "Recursos",
        badgeClass:
          "border-emerald-500/35 bg-emerald-500/15 text-emerald-800 dark:border-emerald-400/30 dark:bg-emerald-400/15 dark:text-emerald-300",
      };
    case "notes":
      return {
        label: "Notas",
        badgeClass:
          "border-cyan-500/35 bg-cyan-500/15 text-cyan-800 dark:border-cyan-400/30 dark:bg-cyan-400/15 dark:text-cyan-300",
      };
  }
}
