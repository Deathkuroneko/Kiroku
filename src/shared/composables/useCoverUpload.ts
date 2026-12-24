import { computed, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useToast } from "primevue/usetoast";

import type { Attachment, AttachmentCategory } from "@/types/core";
import { isTauriRuntime } from "@/api";
import { useUploadQueueStore } from "@/stores/useUploadQueueStore";

export function useCoverUpload(
  getCategory: () => AttachmentCategory,
  getLabel: () => string,
  onUploaded: (attachment: Attachment) => void,
  onActiveJobChange?: (jobId: string | null) => void,
) {
  const toast = useToast();
  const queue = useUploadQueueStore();
  const activeJobId = ref<string | null>(null);

  const currentJob = computed(() => queue.getJob(activeJobId.value));
  const isProcessing = computed(() => currentJob.value?.status === "processing");
  const progressValue = computed(() => currentJob.value?.percent ?? 0);
  const progressStatus = computed(
    () => currentJob.value?.stage || "Procesando imagen...",
  );

  function setJobId(next: string | null) {
    activeJobId.value = next;
    onActiveJobChange?.(next);
  }

  function warnDesktopOnly() {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "El motor AVIF nativo solo funciona dentro de la ventana de escritorio.",
      life: 3500,
    });
  }

  async function trackJob(job: ReturnType<typeof queue.startBytesUpload>) {
    // If the user starts a new image while an earlier unbound job is running, mark old one for cleanup.
    if (activeJobId.value && activeJobId.value !== job.jobId) {
      queue.discardJob(activeJobId.value);
    }
    setJobId(job.jobId);

    try {
      const attachment = await job.promise;
      if (activeJobId.value === job.jobId) {
        setJobId(null);
      }
      if (!job.cleanupOnFinish && !job.attachedTarget) {
        onUploaded(attachment);
      }
    } catch (err) {
      if (activeJobId.value === job.jobId) {
        setJobId(null);
      }
      if (!job.attachedTarget && !job.cleanupOnFinish) {
        toast.add({
          severity: "error",
          summary: "Error procesando portada",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    }
  }

  async function uploadBytes(bytes: Uint8Array) {
    if (!isTauriRuntime()) {
      warnDesktopOnly();
      return;
    }
    const job = queue.startBytesUpload(bytes, getCategory(), getLabel());
    await trackJob(job);
  }

  async function pickLocalFile() {
    if (!isTauriRuntime()) {
      warnDesktopOnly();
      return;
    }
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        title: `Seleccionar ${getLabel().toLowerCase()}`,
        filters: [
          {
            name: "Imágenes",
            extensions: ["png", "jpg", "jpeg", "webp", "avif"],
          },
        ],
      });
      if (typeof selected !== "string" || !selected) return;

      const job = queue.startFileUpload(selected, getCategory(), getLabel());
      await trackJob(job);
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error cargando imagen",
        detail: err instanceof Error ? err.message : String(err),
        life: 4000,
      });
    }
  }

  async function readFromClipboard() {
    try {
      if (!navigator.clipboard?.read) {
        throw new Error("Enfoca el área y presiona Ctrl+V para pegar la imagen.");
      }
      const items = await navigator.clipboard.read();
      for (const item of items) {
        const imgType = item.types.find((t) => t.startsWith("image/"));
        if (imgType) {
          const blob = await item.getType(imgType);
          await uploadBytes(new Uint8Array(await blob.arrayBuffer()));
          return;
        }
      }
      toast.add({
        severity: "info",
        summary: "Portapapeles sin imagen",
        detail: "Copia una imagen primero o presiona Ctrl+V sobre el área.",
        life: 3000,
      });
    } catch (err) {
      toast.add({
        severity: "info",
        summary: "Pega con Ctrl+V",
        detail:
          err instanceof Error
            ? err.message
            : "Enfoca el recuadro y presiona Ctrl+V para pegar la portada.",
        life: 3500,
      });
    }
  }

  return {
    activeJobId,
    isProcessing,
    progressValue,
    progressStatus,
    uploadBytes,
    pickLocalFile,
    readFromClipboard,
  };
}
