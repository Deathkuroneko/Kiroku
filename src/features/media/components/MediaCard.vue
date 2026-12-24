<script setup lang="ts">
import { computed } from "vue";
import { Film } from "@lucide/vue";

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
}>();

const core = useCoreStore();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.item.cover_thumb_path));
const statusMeta = computed(() => getMediaStatusMeta(props.item.status));
const subtypeMeta = computed(() => getMediaSubtypeMeta(props.item.subtype));
const metaSummary = computed(() => formatMediaMetadataSummary(props.item));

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
      'group flex cursor-pointer flex-col overflow-hidden rounded-xl border bg-surface-0 transition-all hover:border-primary-500/60 hover:shadow-md dark:bg-surface-900',
      isHighlighted
        ? 'border-primary-500 ring-2 ring-primary-500/30'
        : 'border-surface-200 dark:border-surface-800',
    ]"
    @click="emit('select', item)"
    @keydown.enter.prevent="emit('select', item)"
    @keydown.space.prevent="emit('select', item)"
  >
    <!-- Adaptive Uncropped Cover -->
    <div
      class="relative flex h-56 w-full items-center justify-center overflow-hidden border-b border-surface-200 bg-surface-100 p-1.5 dark:border-surface-800 dark:bg-surface-950/80"
    >
      <img
        v-if="thumbUrl"
        :src="thumbUrl"
        :alt="item.title"
        class="h-full w-full object-contain transition-transform duration-200 group-hover:scale-[1.02]"
        loading="lazy"
      />
      <Film v-else class="h-10 w-10 text-surface-400 dark:text-surface-600" />

      <!-- Status Badge -->
      <span
        v-if="item.status !== 'none'"
        :class="[
          'absolute top-2 left-2 rounded-full border px-2 py-0.5 text-[10px] font-semibold backdrop-blur-xs',
          statusMeta.badgeClass,
        ]"
      >
        {{ statusMeta.label }}
      </span>

      <!-- Subtype + Year Pill -->
      <span
        class="absolute top-2 right-2 inline-flex items-center gap-1 rounded-full border border-white/15 bg-black/65 px-2 py-0.5 text-[10px] font-medium text-white backdrop-blur-xs"
      >
        <component :is="subtypeMeta.icon" class="h-3 w-3" />
        <span v-if="item.release_year">{{ item.release_year }}</span>
        <span v-else>{{ subtypeMeta.label }}</span>
      </span>
    </div>

    <!-- Card Body -->
    <div class="flex flex-1 flex-col gap-1.5 p-3">
      <h3 class="line-clamp-2 text-sm font-semibold leading-snug text-surface-900 dark:text-surface-100">
        {{ item.title }}
      </h3>

      <p v-if="metaSummary" class="truncate text-[11px] text-surface-500 dark:text-surface-400">
        {{ metaSummary }}
      </p>

      <div v-if="resolvedTags.length > 0" class="mt-auto flex flex-wrap items-center gap-1 pt-1.5">
        <TagBadge
          v-for="tag in resolvedTags.slice(0, 3)"
          :key="tag.id"
          :tag="tag"
          size="sm"
          show-multilingual-tooltip
        />
        <span v-if="resolvedTags.length > 3" class="text-[10px] font-medium text-surface-400">
          +{{ resolvedTags.length - 3 }}
        </span>
      </div>
    </div>
  </article>
</template>
