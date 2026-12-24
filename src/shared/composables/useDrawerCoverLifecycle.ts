import { ref, watch, type Ref } from "vue";

import type { Attachment, AttachmentCategory } from "@/types/core";
import { cleanupAttachmentIfOrphan, isTauriRuntime } from "@/api";
import { useUploadQueueStore } from "@/stores/useUploadQueueStore";

export function useDrawerCoverLifecycle(
  module: AttachmentCategory,
  isOpen: () => boolean,
  coverAttachment: Ref<Attachment | null>,
) {
  const uploadQueue = useUploadQueueStore();
  const activeUploadJobId = ref<string | null>(null);

  let initialAttachmentId: string | null = null;
  let savedInSession = false;
  const sessionUploadedIds = new Set<string>();

  function resetForSession(initialId: string | null) {
    initialAttachmentId = initialId;
    savedInSession = false;
    sessionUploadedIds.clear();
    activeUploadJobId.value = null;
  }

  watch(
    () => coverAttachment.value?.id ?? null,
    (nextId) => {
      if (nextId && nextId !== initialAttachmentId) {
        sessionUploadedIds.add(nextId);
      }
    },
  );

  function cleanupUnsavedSessionUploads() {
    if (activeUploadJobId.value) {
      uploadQueue.discardJob(activeUploadJobId.value);
      activeUploadJobId.value = null;
    }
    if (!isTauriRuntime()) {
      sessionUploadedIds.clear();
      return;
    }
    for (const id of sessionUploadedIds) {
      if (id !== initialAttachmentId) {
        void cleanupAttachmentIfOrphan(id).catch(() => false);
      }
    }
    sessionUploadedIds.clear();
  }

  watch(isOpen, (open, prevOpen) => {
    if (prevOpen && !open && !savedInSession) {
      cleanupUnsavedSessionUploads();
    }
  });

  function completeOnSave(
    entityId: string,
    savedAttachmentId: string | null,
    label: string,
  ): boolean {
    savedInSession = true;
    let attachedPendingJob = false;

    if (activeUploadJobId.value) {
      uploadQueue.attachJobToEntity(activeUploadJobId.value, module, entityId, label);
      activeUploadJobId.value = null;
      attachedPendingJob = true;
    }

    if (isTauriRuntime()) {
      for (const id of sessionUploadedIds) {
        if (id !== savedAttachmentId && id !== initialAttachmentId) {
          void cleanupAttachmentIfOrphan(id).catch(() => false);
        }
      }
    }
    sessionUploadedIds.clear();
    return attachedPendingJob;
  }

  return {
    activeUploadJobId,
    resetForSession,
    completeOnSave,
  };
}
