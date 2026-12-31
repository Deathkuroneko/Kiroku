import { ref, watch, type Ref } from "vue";

import type { Attachment, AttachmentCategory } from "@/types/core";
import { cleanupAttachmentIfOrphan, isTauriRuntime } from "@/api";
import { useUploadQueueStore } from "@/stores/useUploadQueueStore";

export function useDrawerCoverLifecycle(
  module: AttachmentCategory,
  isOpen: () => boolean,
  coverAttachment: Ref<Attachment | null>,
  shouldPreserveCurrentOnClose?: () => boolean,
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

  function trackRestoredDraftCover(attachmentId: string | null) {
    if (attachmentId) {
      sessionUploadedIds.add(attachmentId);
    }
  }

  function cleanupUnsavedSessionUploads(forceAll = false) {
    if (activeUploadJobId.value) {
      uploadQueue.discardJob(activeUploadJobId.value);
      activeUploadJobId.value = null;
    }
    const preserveId =
      !forceAll && shouldPreserveCurrentOnClose?.()
        ? (coverAttachment.value?.id ?? null)
        : null;

    if (!isTauriRuntime()) {
      sessionUploadedIds.clear();
      if (preserveId) sessionUploadedIds.add(preserveId);
      return;
    }
    for (const id of sessionUploadedIds) {
      if (id !== initialAttachmentId && id !== preserveId) {
        void cleanupAttachmentIfOrphan(id).catch(() => false);
      }
    }
    sessionUploadedIds.clear();
    if (preserveId) {
      sessionUploadedIds.add(preserveId);
    }
  }

  function discardDraftCover() {
    if (coverAttachment.value?.id) {
      sessionUploadedIds.add(coverAttachment.value.id);
    }
    cleanupUnsavedSessionUploads(true);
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
    trackRestoredDraftCover,
    discardDraftCover,
    completeOnSave,
  };
}
