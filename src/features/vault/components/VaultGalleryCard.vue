<script setup lang="ts">
import { computed } from "vue";
import { AlertTriangle, Star } from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { VaultItemDto } from "@/types/vault";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import TagBadge from "@/shared/components/TagBadge.vue";
import VaultCoverPlaceholder from "@/features/vault/components/VaultCoverPlaceholder.vue";
import VaultFileExtBadge from "@/features/vault/components/VaultFileExtBadge.vue";
import {
  getExecutionMeta,
  getStatusMeta,
  getStorageMeta,
} from "@/features/vault/constants/vaultOptions";

const props = defineProps<{
  item: VaultItemDto;
  isHighlighted: boolean;
  isMissingLocal: boolean;
}>();

const emit = defineEmits<{
  select: [item: VaultItemDto];
}>();

const core = useCoreStore();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.item.cover_thumb_path));
const statusMeta = computed(() => getStatusMeta(props.item.status));
const execMeta = computed(() => getExecutionMeta(props.item.execution_type));
const storageMeta = computed(() => getStorageMeta(props.item.storage_status));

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
    <!-- Uncropped Cover Header -->
    <div
      class="relative flex h-48 w-full items-center justify-center overflow-hidden border-b border-surface-200 bg-surface-100 p-1.5 dark:border-surface-800 dark:bg-surface-950/80"
    >
      <img
        v-if="thumbUrl"
        :src="thumbUrl"
        :alt="item.title"
        class="h-full w-full object-contain transition-transform duration-200 group-hover:scale-[1.02]"
        loading="lazy"
      />
      <VaultCoverPlaceholder
        v-else
        :file-ext="item.file_ext"
        :file-name="item.file_name"
        :execution-type="item.execution_type"
        size="md"
      />

      <!-- Corner Status Badge -->
      <span
        :class="[
          'absolute top-2 left-2 rounded-full border px-2 py-0.5 text-[10px] font-semibold backdrop-blur-xs',
          statusMeta.badgeClass,
        ]"
      >
        {{ statusMeta.label }}
      </span>

      <!-- Corner Rating Badge -->
      <span
        v-if="item.rating"
        class="absolute top-2 right-2 inline-flex items-center gap-0.5 rounded-full border border-amber-500/40 bg-black/70 px-2 py-0.5 text-[11px] font-semibold text-amber-300 backdrop-blur-xs"
      >
        <Star class="h-3 w-3 fill-amber-400 text-amber-400" />
        {{ item.rating }}
      </span>

      <!-- Missing Local File Pill -->
      <span
        v-if="isMissingLocal"
        class="absolute right-2 bottom-2 inline-flex items-center gap-1 rounded-full border border-amber-500/40 bg-amber-950/85 px-2 py-0.5 text-[10px] font-medium text-amber-300"
      >
        <AlertTriangle class="h-3 w-3" />
        Sin archivo PC
      </span>
    </div>

    <!-- Compact Card Body -->
    <div class="flex flex-1 flex-col gap-2 p-3">
      <div class="flex items-start justify-between gap-2">
        <h3 class="line-clamp-2 text-sm font-semibold leading-snug text-surface-900 dark:text-surface-100">
          {{ item.title }}
        </h3>
        <span
          v-if="item.version_label"
          class="shrink-0 rounded border border-surface-300 bg-surface-100 px-1.5 py-0.5 font-mono text-[10px] font-medium text-surface-700 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300"
        >
          {{ item.version_label }}
        </span>
      </div>

      <div class="flex flex-wrap items-center gap-1">
        <span :class="['rounded-full border px-2 py-0.5 text-[10px] font-medium', execMeta.badgeClass]">
          {{ execMeta.label }}
        </span>
        <span :class="['rounded-full border px-2 py-0.5 text-[10px] font-medium', storageMeta.badgeClass]">
          {{ storageMeta.label }}
        </span>
        <VaultFileExtBadge
          :file-ext="item.file_ext"
          :file-name="item.file_name"
          :execution-type="item.execution_type"
        />
      </div>

      <div v-if="resolvedTags.length > 0" class="mt-auto flex flex-wrap items-center gap-1 pt-1">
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
