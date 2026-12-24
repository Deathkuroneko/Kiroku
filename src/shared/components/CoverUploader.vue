<script setup lang="ts">
import { computed, ref } from "vue";
import Button from "primevue/button";
import ProgressBar from "primevue/progressbar";
import { ClipboardPaste, Maximize2, Trash2, Upload } from "@lucide/vue";

import type { Attachment, AttachmentCategory } from "@/types/core";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { useCoverUpload } from "@/shared/composables/useCoverUpload";
import ImageLightbox from "@/shared/components/ImageLightbox.vue";

const props = withDefaults(
  defineProps<{
    modelValue: Attachment | null;
    category: AttachmentCategory;
    label?: string;
    activeJobId?: string | null;
  }>(),
  {
    label: "Portada",
    activeJobId: null,
  },
);

const emit = defineEmits<{
  "update:modelValue": [value: Attachment | null];
  "update:activeJobId": [jobId: string | null];
}>();

const { resolveAssetUrl } = useAssetUrl();
const isDragging = ref(false);
const lightboxOpen = ref(false);

const {
  isProcessing,
  progressValue,
  progressStatus,
  uploadBytes,
  pickLocalFile,
  readFromClipboard,
} = useCoverUpload(
  () => props.category,
  () => props.label,
  (attachment) => emit("update:modelValue", attachment),
  (jobId) => emit("update:activeJobId", jobId),
);

const thumbSrc = computed(() => resolveAssetUrl(props.modelValue?.thumb_path));
const fullSrc = computed(() => resolveAssetUrl(props.modelValue?.relative_path));

async function handlePasteEvent(event: ClipboardEvent) {
  const items = event.clipboardData?.items;
  if (!items) return;
  const imgItem = Array.from(items).find((item) => item.type.startsWith("image/"));
  if (!imgItem) return;

  event.preventDefault();
  const file = imgItem.getAsFile();
  if (!file) return;
  await uploadBytes(new Uint8Array(await file.arrayBuffer()));
}

async function handleDrop(event: DragEvent) {
  isDragging.value = false;
  const files = event.dataTransfer?.files;
  if (!files || files.length === 0) return;
  const imgFile = Array.from(files).find((f) => f.type.startsWith("image/"));
  if (!imgFile) return;
  await uploadBytes(new Uint8Array(await imgFile.arrayBuffer()));
}
</script>

<template>
  <div class="flex flex-col gap-2.5">
    <div
      tabindex="0"
      :class="[
        'group relative flex flex-col items-center justify-center gap-3 rounded-xl border border-dashed p-4 text-center transition-colors outline-none focus:border-primary-500 focus:ring-2 focus:ring-primary-500/20',
        isDragging
          ? 'border-primary-500 bg-primary-500/10'
          : 'border-surface-300 bg-surface-50/70 dark:border-surface-700 dark:bg-surface-950/60',
      ]"
      @paste="handlePasteEvent"
      @dragover.prevent="isDragging = true"
      @dragleave.prevent="isDragging = false"
      @drop.prevent="handleDrop"
    >
      <div
        v-if="modelValue && thumbSrc"
        class="relative flex h-44 w-full max-w-xs items-center justify-center overflow-hidden rounded-lg border border-surface-200 bg-surface-100 dark:border-surface-800 dark:bg-surface-900"
      >
        <img
          :src="thumbSrc"
          :alt="label"
          class="h-full w-full cursor-zoom-in object-contain"
          @click="lightboxOpen = true"
        />
        <div class="absolute top-2 right-2 flex items-center gap-1">
          <Button
            rounded
            size="small"
            severity="secondary"
            v-tooltip.top="'Ampliar en HD'"
            class="!h-7 !w-7 !bg-black/65 !text-white hover:!bg-black/85"
            @click="lightboxOpen = true"
          >
            <template #icon>
              <Maximize2 class="h-3.5 w-3.5" />
            </template>
          </Button>
          <Button
            rounded
            size="small"
            severity="danger"
            v-tooltip.top="'Quitar portada'"
            class="!h-7 !w-7"
            @click="emit('update:modelValue', null)"
          >
            <template #icon>
              <Trash2 class="h-3.5 w-3.5" />
            </template>
          </Button>
        </div>
      </div>

      <div class="flex flex-wrap items-center justify-center gap-2">
        <Button
          size="small"
          :label="modelValue ? 'Cambiar imagen' : 'Elegir imagen'"
          :loading="isProcessing"
          @click="pickLocalFile"
        >
          <template #icon>
            <Upload class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
        <Button
          size="small"
          severity="secondary"
          outlined
          label="Pegar portada"
          :disabled="isProcessing"
          @click="readFromClipboard"
        >
          <template #icon>
            <ClipboardPaste class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>

      <p class="text-[11px] text-surface-500 dark:text-surface-400">
        Arrastra una imagen aquí o enfoca el área y pulsa
        <kbd class="rounded border border-surface-300 px-1 py-0.5 font-mono text-[10px] dark:border-surface-700">
          Ctrl+V
        </kbd>
        (AVIF automático · {{ category }})
      </p>
    </div>

    <div v-if="isProcessing" class="space-y-1">
      <div class="flex items-center justify-between text-xs">
        <span class="text-surface-600 dark:text-surface-300">{{ progressStatus }}</span>
        <span class="font-mono text-surface-500">{{ progressValue }}%</span>
      </div>
      <ProgressBar :value="progressValue" :show-value="false" class="!h-1.5" />
      <p class="text-[10px] text-surface-400">
        Puedes pulsar Guardar ahora: la portada se vinculará automáticamente al terminar.
      </p>
    </div>

    <ImageLightbox
      v-model:visible="lightboxOpen"
      :src="fullSrc ?? thumbSrc"
      :alt="label"
      :caption="modelValue ? `${modelValue.width ?? '?'}×${modelValue.height ?? '?'} · ${modelValue.relative_path}` : ''"
    />
  </div>
</template>
