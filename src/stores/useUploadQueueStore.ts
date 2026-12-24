import { computed, reactive, ref } from "vue";
import { defineStore } from "pinia";
import type { UnlistenFn } from "@tauri-apps/api/event";

import type { Attachment, AttachmentCategory } from "@/types/core";
import {
  attachCoverToEntity,
  cleanupAttachmentIfOrphan,
  isTauriRuntime,
  onImageProgress,
  processImageBytes,
  processImageFile,
} from "@/api";
import { useTechStore } from "@/stores/useTechStore";
import { useMediaStore } from "@/stores/useMediaStore";
import { useVaultStore } from "@/stores/useVaultStore";

export interface UploadTarget {
  module: AttachmentCategory;
  entityId: string;
}

export interface UploadJob {
  jobId: string;
  category: AttachmentCategory;
  label: string;
  percent: number;
  stage: string;
  status: "processing" | "done" | "error";
  attachment: Attachment | null;
  error: string | null;
  attachedTarget: UploadTarget | null;
  cleanupOnFinish: boolean;
  promise: Promise<Attachment>;
}

export interface UploadQueueNotice {
  id: number;
  severity: "success" | "error" | "info";
  summary: string;
  detail: string;
}

export const useUploadQueueStore = defineStore("uploadQueue", () => {
  const jobs = ref<UploadJob[]>([]);
  const lastNotice = ref<UploadQueueNotice | null>(null);

  let noticeSeq = 0;
  let listenerPromise: Promise<UnlistenFn | null> | null = null;

  const activeJobs = computed(() =>
    jobs.value.filter((j) => j.status === "processing"),
  );

  function pushNotice(
    severity: UploadQueueNotice["severity"],
    summary: string,
    detail: string,
  ) {
    lastNotice.value = {
      id: ++noticeSeq,
      severity,
      summary,
      detail,
    };
  }

  function ensureProgressListener() {
    if (!isTauriRuntime() || listenerPromise) return;
    listenerPromise = onImageProgress((payload) => {
      const target = jobs.value.find((j) => j.jobId === payload.job_id);
      if (!target) return;
      target.percent = Math.min(100, Math.max(0, Math.round(payload.progress)));
      if (payload.status) target.stage = payload.status;
    }).catch(() => {
      listenerPromise = null;
      return null;
    });
  }

  function nextJobId(category: AttachmentCategory): string {
    return `cover_${category}_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`;
  }

  function removeJob(jobId: string, delayMs = 0) {
    const prune = () => {
      jobs.value = jobs.value.filter((j) => j.jobId !== jobId);
    };
    if (delayMs > 0) {
      setTimeout(prune, delayMs);
    } else {
      prune();
    }
  }

  async function refreshModuleStore(module: AttachmentCategory) {
    if (module === "tech") {
      const tech = useTechStore();
      await tech.fetchSnippets(tech.page);
    } else if (module === "media") {
      const media = useMediaStore();
      await media.fetchItems(media.page);
    } else if (module === "vault") {
      const vault = useVaultStore();
      await vault.fetchItems(vault.page);
    }
  }

  async function finalizeAttachmentForTarget(
    target: UploadTarget,
    attachment: Attachment,
    label: string,
  ) {
    try {
      await attachCoverToEntity(target.module, target.entityId, attachment.id);
      await refreshModuleStore(target.module);
      pushNotice("success", "Portada lista y vinculada", label);
    } catch (err) {
      pushNotice(
        "error",
        "Error vinculando portada",
        err instanceof Error ? err.message : String(err),
      );
    }
  }

  function registerJob(
    category: AttachmentCategory,
    label: string,
    initialStage: string,
    runner: (jobId: string) => Promise<Attachment>,
  ): UploadJob {
    ensureProgressListener();
    const jobId = nextJobId(category);

    let resolvePromise!: (att: Attachment) => void;
    let rejectPromise!: (err: unknown) => void;
    const promise = new Promise<Attachment>((res, rej) => {
      resolvePromise = res;
      rejectPromise = rej;
    });

    const job = reactive<UploadJob>({
      jobId,
      category,
      label,
      percent: 5,
      stage: initialStage,
      status: "processing",
      attachment: null,
      error: null,
      attachedTarget: null,
      cleanupOnFinish: false,
      promise,
    }) as UploadJob;

    jobs.value = [...jobs.value, job];

    void runner(jobId)
      .then(async (attachment) => {
        job.attachment = attachment;
        job.percent = 100;
        job.stage = "Completado";
        job.status = "done";
        resolvePromise(attachment);

        if (job.cleanupOnFinish) {
          await cleanupAttachmentIfOrphan(attachment.id).catch(() => false);
          removeJob(jobId);
          return;
        }

        if (job.attachedTarget) {
          const target = job.attachedTarget;
          await finalizeAttachmentForTarget(target, attachment, job.label);
        }

        removeJob(jobId, 500);
      })
      .catch((err) => {
        const message = err instanceof Error ? err.message : String(err);
        job.status = "error";
        job.error = message;
        rejectPromise(err);

        if (job.attachedTarget) {
          pushNotice("error", "Error procesando portada en segundo plano", message);
        }
        removeJob(jobId, 400);
      });

    return job;
  }

  function startFileUpload(
    sourcePath: string,
    category: AttachmentCategory,
    label: string,
  ): UploadJob {
    return registerJob(category, label, "Leyendo imagen...", (jobId) =>
      processImageFile(sourcePath, category, jobId),
    );
  }

  function startBytesUpload(
    bytes: Uint8Array,
    category: AttachmentCategory,
    label: string,
  ): UploadJob {
    return registerJob(category, label, "Procesando imagen...", (jobId) =>
      processImageBytes(bytes, category, jobId),
    );
  }

  function getJob(jobId: string | null): UploadJob | undefined {
    if (!jobId) return undefined;
    return jobs.value.find((j) => j.jobId === jobId);
  }

  function attachJobToEntity(
    jobId: string,
    module: AttachmentCategory,
    entityId: string,
    labelOverride?: string,
  ) {
    const job = jobs.value.find((j) => j.jobId === jobId);
    if (!job) return;
    if (labelOverride) job.label = labelOverride;
    job.cleanupOnFinish = false;
    job.attachedTarget = { module, entityId };

    if (job.status === "done" && job.attachment) {
      void finalizeAttachmentForTarget(job.attachedTarget, job.attachment, job.label);
    }
  }

  function discardJob(jobId: string) {
    const job = jobs.value.find((j) => j.jobId === jobId);
    if (!job) return;
    job.attachedTarget = null;
    job.cleanupOnFinish = true;

    if (job.status === "done" && job.attachment) {
      void cleanupAttachmentIfOrphan(job.attachment.id).catch(() => false);
      removeJob(jobId);
    }
  }

  return {
    jobs,
    activeJobs,
    lastNotice,
    startFileUpload,
    startBytesUpload,
    getJob,
    attachJobToEntity,
    discardJob,
  };
});
