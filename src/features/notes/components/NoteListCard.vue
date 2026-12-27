<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Eye, Folder, Image as ImageIcon, Pencil, Star, Trash2 } from "@lucide/vue";

import type { NoteSummaryDto } from "@/types/notes";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import { formatRelativeDateTime } from "@/shared/utils/formatters";
import TagBadge from "@/shared/components/TagBadge.vue";

const props = defineProps<{
  note: NoteSummaryDto;
  highlighted: boolean;
}>();

const emit = defineEmits<{
  quickView: [note: NoteSummaryDto];
  open: [note: NoteSummaryDto];
  toggleFavorite: [note: NoteSummaryDto];
  delete: [note: NoteSummaryDto];
}>();

const cardEl = ref<HTMLElement | null>(null);

watch(
  () => props.highlighted,
  (active) => {
    if (active) {
      cardEl.value?.scrollIntoView({ behavior: "smooth", block: "center" });
    }
  },
  { immediate: true },
);

const locationLabel = computed(() => {
  if (props.note.topic_name && props.note.subtopic_name) {
    return `${props.note.topic_name} › ${props.note.subtopic_name}`;
  }
  if (props.note.topic_name) {
    return props.note.topic_name;
  }
  return "Sin tema";
});

const locationBadgeClass = computed(() => {
  if (props.note.topic_color) {
    return getTagColorStyle(props.note.topic_color).badgeClass;
  }
  return "border-surface-300/80 bg-surface-100 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300";
});
</script>

<template>
  <article
    ref="cardEl"
    :class="[
      'flex flex-col gap-2 rounded-xl border px-3.5 py-3 transition-all sm:flex-row sm:items-start sm:justify-between',
      highlighted
        ? 'border-primary-500 bg-primary-500/8 ring-2 ring-primary-500/35 dark:border-primary-400 dark:bg-primary-400/12'
        : 'border-surface-200 bg-surface-0 hover:border-surface-300 dark:border-surface-800 dark:bg-surface-900 dark:hover:border-surface-700',
    ]"
  >
    <div class="min-w-0 flex-1 space-y-1.5">
      <div class="flex flex-wrap items-center gap-1.5">
        <button
          type="button"
          class="cursor-pointer rounded p-0.5 text-surface-400 transition-colors hover:text-amber-500"
          :aria-label="note.is_favorite ? 'Quitar de favoritos' : 'Marcar como favorito'"
          @click="emit('toggleFavorite', note)"
        >
          <Star
            :class="[
              'h-4 w-4',
              note.is_favorite ? 'fill-amber-400 text-amber-500' : 'text-surface-400',
            ]"
          />
        </button>

        <button
          type="button"
          class="min-w-0 cursor-pointer truncate text-left text-sm font-semibold text-surface-900 transition-colors hover:text-primary-600 hover:underline dark:text-surface-100 dark:hover:text-primary-300"
          @click="emit('quickView', note)"
        >
          {{ note.title }}
        </button>

        <span
          :class="[
            'inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-medium',
            locationBadgeClass,
          ]"
        >
          <Folder class="h-2.5 w-2.5 shrink-0" />
          {{ locationLabel }}
        </span>

        <span
          v-if="note.attachments_count > 0"
          class="inline-flex shrink-0 items-center gap-1 rounded-full border border-cyan-500/30 bg-cyan-500/10 px-2 py-0.5 text-[10px] font-medium text-cyan-700 dark:border-cyan-400/30 dark:bg-cyan-400/12 dark:text-cyan-300"
          :title="`${note.attachments_count} imagen(es) adjunta(s)`"
        >
          <ImageIcon class="h-2.5 w-2.5 shrink-0" />
          {{ note.attachments_count }}
        </span>
      </div>

      <p
        v-if="note.excerpt"
        class="line-clamp-2 cursor-pointer text-xs leading-relaxed text-surface-600 transition-colors hover:text-surface-900 dark:text-surface-300 dark:hover:text-surface-100"
        @click="emit('quickView', note)"
      >
        {{ note.excerpt }}
      </p>

      <div class="flex flex-wrap items-center gap-1.5 pt-0.5">
        <TagBadge
          v-for="tag in note.tags"
          :key="tag.id"
          :tag="tag"
          size="sm"
          show-multilingual-tooltip
        />
        <span class="text-[11px] text-surface-400 dark:text-surface-500">
          {{ formatRelativeDateTime(note.updated_at) }}
        </span>
      </div>
    </div>

    <!-- High-Contrast 1-Click Actions -->
    <div class="flex shrink-0 items-center gap-1.5 self-end sm:self-center">
      <button
        type="button"
        title="Vista rápida (leer y copiar)"
        aria-label="Vista rápida de la nota"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:border-cyan-500/60 hover:bg-cyan-500/15 hover:text-cyan-700 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:border-cyan-400/60 dark:hover:bg-cyan-500/20 dark:hover:text-cyan-300"
        @click="emit('quickView', note)"
      >
        <Eye class="h-4 w-4" :stroke-width="2" />
      </button>

      <button
        type="button"
        title="Abrir / Editar nota"
        aria-label="Abrir y editar nota"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:border-slate-400 hover:bg-slate-200/90 hover:text-slate-950 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:border-zinc-500 dark:hover:bg-zinc-700 dark:hover:text-white"
        @click="emit('open', note)"
      >
        <Pencil class="h-4 w-4" :stroke-width="2" />
      </button>

      <button
        type="button"
        title="Enviar a papelera"
        aria-label="Enviar nota a papelera"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-red-300/60 bg-red-50/70 text-red-600 transition-colors hover:border-red-500 hover:bg-red-600 hover:text-white dark:border-red-500/35 dark:bg-red-950/35 dark:text-red-400 dark:hover:border-red-500 dark:hover:bg-red-600 dark:hover:text-white"
        @click="emit('delete', note)"
      >
        <Trash2 class="h-4 w-4" :stroke-width="2" />
      </button>
    </div>
  </article>
</template>
