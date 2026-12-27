<script setup lang="ts">
import { CornerDownLeft, Maximize2, Paperclip, Trash2 } from "@lucide/vue";

import type { NoteAttachmentDto } from "@/types/notes";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";

withDefaults(
  defineProps<{
    attachments: NoteAttachmentDto[];
    readonly?: boolean;
  }>(),
  {
    readonly: false,
  },
);

const emit = defineEmits<{
  openLightbox: [payload: { src: string; alt: string }];
  insertRef: [attachment: NoteAttachmentDto];
  remove: [attachment: NoteAttachmentDto];
}>();

const { resolveAssetUrl } = useAssetUrl();

function handleZoom(att: NoteAttachmentDto) {
  const src = resolveAssetUrl(att.file_path);
  if (src) {
    emit("openLightbox", { src, alt: "Imagen adjunta de nota" });
  }
}
</script>

<template>
  <div
    v-if="attachments.length > 0"
    class="flex flex-col gap-2 border-t border-surface-200 bg-surface-50/70 px-3.5 py-2.5 dark:border-surface-800 dark:bg-surface-950/60"
  >
    <div class="flex items-center gap-1.5 text-[11px] font-semibold text-surface-600 dark:text-surface-300">
      <Paperclip class="h-3.5 w-3.5 text-cyan-600 dark:text-cyan-400" />
      <span>Imágenes adjuntas ({{ attachments.length }})</span>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <div
        v-for="att in attachments"
        :key="att.id"
        class="flex items-center gap-2 rounded-lg border border-surface-200 bg-surface-0 p-1.5 pr-2 dark:border-surface-800 dark:bg-surface-900"
      >
        <button
          type="button"
          class="h-11 w-11 shrink-0 cursor-zoom-in overflow-hidden rounded-md border border-surface-200 bg-surface-100 dark:border-surface-700 dark:bg-surface-950"
          title="Ampliar imagen"
          @click="handleZoom(att)"
        >
          <img
            v-if="resolveAssetUrl(att.thumb_path)"
            :src="resolveAssetUrl(att.thumb_path)!"
            alt="Miniatura adjunta"
            class="h-full w-full object-cover"
            loading="lazy"
          />
        </button>

        <div class="flex items-center gap-1">
          <button
            type="button"
            title="Ampliar imagen"
            aria-label="Ampliar imagen"
            class="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:bg-slate-200 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:bg-zinc-700"
            @click="handleZoom(att)"
          >
            <Maximize2 class="h-3.5 w-3.5" :stroke-width="2" />
          </button>

          <button
            v-if="!readonly"
            type="button"
            title="Insertar referencia en el cursor"
            aria-label="Insertar imagen en el texto"
            class="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:border-cyan-500/60 hover:bg-cyan-500/15 hover:text-cyan-700 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:border-cyan-400/60 dark:hover:text-cyan-300"
            @click="emit('insertRef', att)"
          >
            <CornerDownLeft class="h-3.5 w-3.5" :stroke-width="2" />
          </button>

          <button
            v-if="!readonly"
            type="button"
            title="Quitar imagen de la nota"
            aria-label="Quitar adjunto"
            class="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-red-300/60 bg-red-50/70 text-red-600 transition-colors hover:border-red-500 hover:bg-red-600 hover:text-white dark:border-red-500/35 dark:bg-red-950/35 dark:text-red-400 dark:hover:border-red-500 dark:hover:bg-red-600 dark:hover:text-white"
            @click="emit('remove', att)"
          >
            <Trash2 class="h-3.5 w-3.5" :stroke-width="2" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
