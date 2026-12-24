<script setup lang="ts">
import { computed } from "vue";
import { ChevronRight, Film, Pencil, Trash2 } from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { MediaItemDto } from "@/types/media";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import TagBadge from "@/shared/components/TagBadge.vue";
import {
  formatMediaMetadataSummary,
  getMediaStatusMeta,
  getMediaSubtypeMeta,
} from "@/features/media/constants/mediaOptions";

const props = defineProps<{
  item: MediaItemDto;
  isHighlighted: boolean;
}>();

const emit = defineEmits<{
  select: [item: MediaItemDto];
  edit: [item: MediaItemDto];
  trash: [item: MediaItemDto];
}>();

const core = useCoreStore();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.item.cover_thumb_path));
const statusMeta = computed(() => getMediaStatusMeta(props.item.status));
const subtypeMeta = computed(() => getMediaSubtypeMeta(props.item.subtype));
const metaSummary = computed(() => formatMediaMetadataSummary(props.item));
const subtleAlt = computed(
  () => props.item.alt_title_en || props.item.alt_title_romaji || props.item.alt_title_jp,
);

const resolvedTags = computed<Tag[]>(() =>
  props.item.tag_ids
    .map((id) => core.tagMap.get(id))
    .filter((t): t is Tag => t !== undefined),
);
</script>

<template>
  <article
    role="button"
    tabindex="0"
    :class="[
      'flex w-full cursor-pointer items-center gap-3.5 rounded-xl border bg-surface-0 px-3.5 py-2.5 text-left transition-colors hover:border-primary-500/50 hover:bg-surface-50 dark:bg-surface-900 dark:hover:bg-surface-800/60',
      isHighlighted
        ? 'border-primary-500 ring-2 ring-primary-500/30'
        : 'border-surface-200 dark:border-surface-800',
    ]"
    @click="emit('select', item)"
    @keydown.enter.prevent="emit('select', item)"
    @keydown.space.prevent="emit('select', item)"
  >
    <div
      class="flex h-16 w-20 shrink-0 items-center justify-center overflow-hidden rounded-md border border-surface-200 bg-surface-100 p-0.5 dark:border-surface-700 dark:bg-surface-950/80"
    >
      <img
        v-if="thumbUrl"
        :src="thumbUrl"
        :alt="item.title"
        class="h-full w-full object-contain"
        loading="lazy"
      />
      <Film v-else class="h-5 w-5 text-surface-400" />
    </div>

    <div class="flex min-w-0 flex-1 flex-col gap-1">
      <div class="flex flex-wrap items-center gap-2">
        <h3 class="truncate text-sm font-semibold text-surface-900 dark:text-surface-100">
          {{ item.title }}
        </h3>
        <span
          v-if="subtleAlt"
          class="truncate text-xs text-surface-500 dark:text-surface-400"
        >
          {{ subtleAlt }}
        </span>
      </div>

      <div class="flex flex-wrap items-center gap-1.5">
        <span class="rounded border border-surface-200 bg-surface-50 px-1.5 py-0.5 text-[10px] font-medium text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300">
          {{ [item.title_name, item.collection_name].filter(Boolean).join(" › ") }}
        </span>

        <span :class="['inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-medium', subtypeMeta.badgeClass]">
          <component :is="subtypeMeta.icon" class="h-2.5 w-2.5" />
          {{ subtypeMeta.label }}
        </span>

        <span :class="['rounded-full border px-2 py-0.5 text-[10px] font-medium', statusMeta.badgeClass]">
          {{ statusMeta.label }}
        </span>

        <span v-if="metaSummary" class="text-[11px] text-surface-500 dark:text-surface-400">
          {{ metaSummary }}
        </span>

        <TagBadge
          v-for="tag in resolvedTags.slice(0, 4)"
          :key="tag.id"
          :tag="tag"
          size="sm"
          show-multilingual-tooltip
        />
        <span v-if="resolvedTags.length > 4" class="text-[10px] font-medium text-surface-400">
          +{{ resolvedTags.length - 4 }}
        </span>
      </div>
    </div>

    <div class="flex shrink-0 items-center gap-1.5">
      <button
        type="button"
        aria-label="Editar ficha"
        title="Editar"
        class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-surface-200 bg-surface-100/80 text-surface-700 transition-colors hover:border-surface-300 hover:bg-surface-200/80 hover:text-surface-900 dark:border-surface-700/80 dark:bg-surface-800/80 dark:text-surface-200 dark:hover:border-surface-600 dark:hover:bg-surface-700"
        @click.stop="emit('edit', item)"
      >
        <Pencil :size="16" />
      </button>
      <button
        type="button"
        aria-label="Mover a papelera"
        title="Mover a papelera"
        class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-surface-200 bg-surface-100/80 text-surface-700 transition-colors hover:border-rose-300 hover:bg-rose-500/12 hover:text-rose-600 dark:border-surface-700/80 dark:bg-surface-800/80 dark:text-surface-200 dark:hover:border-rose-500/40 dark:hover:bg-rose-500/15 dark:hover:text-rose-400"
        @click.stop="emit('trash', item)"
      >
        <Trash2 :size="16" />
      </button>
      <span
        class="flex h-8 w-8 items-center justify-center rounded-lg border border-surface-200 bg-surface-100/80 text-surface-700 transition-colors dark:border-surface-700/80 dark:bg-surface-800/80 dark:text-surface-200"
        title="Ver ficha"
      >
        <ChevronRight :size="16" />
      </span>
    </div>
  </article>
</template>
