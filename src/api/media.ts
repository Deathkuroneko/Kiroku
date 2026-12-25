import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { appDataDir, join } from "@tauri-apps/api/path";
import type { Attachment, AttachmentCategory } from "@/types/core";

export type MediaCategory = AttachmentCategory;

export interface ImageProgressPayload {
  job_id: string;
  category: AttachmentCategory;
  status: string;
  progress: number;
}

export interface OrphanCleanupReport {
  db_rows_removed: number;
  files_removed: number;
  bytes_freed: number;
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function processImageFile(
  sourcePath: string,
  category: AttachmentCategory,
  jobId?: string,
): Promise<Attachment> {
  return invoke<Attachment>("process_image_file", {
    sourcePath,
    category,
    jobId: jobId ?? null,
  });
}

export async function processImageBytes(
  bytes: Uint8Array | number[],
  category: AttachmentCategory,
  jobId?: string,
): Promise<Attachment> {
  const payloadBytes = bytes instanceof Uint8Array ? Array.from(bytes) : bytes;
  return invoke<Attachment>("process_image_bytes", {
    bytes: payloadBytes,
    category,
    jobId: jobId ?? null,
  });
}

export async function onImageProgress(
  handler: (payload: ImageProgressPayload) => void,
): Promise<UnlistenFn> {
  return listen<ImageProgressPayload>("image-progress", (event) => {
    handler(event.payload);
  });
}

async function resolveEffectiveDataDir(): Promise<string> {
  const baseDir = await appDataDir();
  return import.meta.env.DEV ? join(baseDir, "dev") : baseDir;
}

export async function resolveAttachmentAssetUrl(relativePath: string): Promise<string> {
  const baseDir = await resolveEffectiveDataDir();
  const segments = relativePath.split("/").filter(Boolean);
  const fullPath = await join(baseDir, ...segments);
  return convertFileSrc(fullPath);
}

export async function resolveAttachmentAbsolutePath(relativePath: string): Promise<string> {
  const baseDir = await resolveEffectiveDataDir();
  const segments = relativePath.split("/").filter(Boolean);
  return join(baseDir, ...segments);
}

export async function cleanupAttachmentIfOrphan(attachmentId: string): Promise<boolean> {
  return invoke<boolean>("cleanup_attachment_if_orphan", { attachmentId });
}

export async function sweepOrphanAttachments(): Promise<OrphanCleanupReport> {
  return invoke<OrphanCleanupReport>("sweep_orphan_attachments");
}

export async function attachCoverToEntity(
  module: AttachmentCategory,
  entityId: string,
  attachmentId: string,
): Promise<void> {
  await invoke<void>("attach_cover_to_entity", {
    module,
    entityId,
    attachmentId,
  });
}
