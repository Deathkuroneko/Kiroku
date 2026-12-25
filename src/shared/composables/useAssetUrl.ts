import { ref } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import { appDataDir, join } from "@tauri-apps/api/path";
import { isTauriRuntime } from "@/api/media";

const cachedBaseDir = ref<string | null>(null);
let pendingResolve: Promise<string | null> | null = null;

async function loadBaseDir(): Promise<string | null> {
  if (cachedBaseDir.value) {
    return cachedBaseDir.value;
  }
  if (!isTauriRuntime()) {
    return null;
  }
  if (!pendingResolve) {
    pendingResolve = appDataDir()
      .then(async (dir) => {
        const resolved = import.meta.env.DEV ? await join(dir, "dev") : dir;
        cachedBaseDir.value = resolved;
        return resolved;
      })
      .catch(() => null)
      .finally(() => {
        pendingResolve = null;
      });
  }
  return pendingResolve;
}

function joinWithBase(baseDir: string, relativePath: string): string {
  const usesBackslash = baseDir.includes("\\");
  const sep = usesBackslash ? "\\" : "/";
  const cleanBase = baseDir.replace(/[\\/]+$/, "");
  const segments = relativePath
    .split(/[\\/]+/)
    .filter((seg) => seg.length > 0 && seg !== ".");

  return [cleanBase, ...segments].join(sep);
}

export function useAssetUrl() {
  if (!cachedBaseDir.value && isTauriRuntime()) {
    void loadBaseDir();
  }

  function resolveAbsolutePath(relativePath?: string | null): string | null {
    const trimmed = relativePath?.trim();
    if (!trimmed || !cachedBaseDir.value) {
      return null;
    }
    return joinWithBase(cachedBaseDir.value, trimmed);
  }

  function resolveAssetUrl(relativePath?: string | null): string | null {
    const absPath = resolveAbsolutePath(relativePath);
    if (!absPath) {
      return null;
    }
    return convertFileSrc(absPath);
  }

  return {
    assetBaseDir: cachedBaseDir,
    ensureBaseDir: loadBaseDir,
    resolveAbsolutePath,
    resolveAssetUrl,
  };
}
