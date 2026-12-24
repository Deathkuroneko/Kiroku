<script setup lang="ts">
import { computed } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import {
  ExternalLink as ExternalLinkIcon,
  Film,
  Pencil,
  Trash2,
} from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { MediaItemDto } from "@/types/media";
import { openExternalUrl } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import TagBadge from "@/shared/components/TagBadge.vue";
import {
  getMediaDetailRows,
  getMediaStatusMeta,
  getMediaSubtypeMeta,
} from "@/features/media/constants/mediaOptions";

const props = defineProps<{
  visible: boolean;
  item: MediaItemDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
  edit: [item: MediaItemDto];
  trash: [item: MediaItemDto];
  previewCover: [src: string, caption: string];
  tagClick: [tagId: string];
}>();

const core = useCoreStore();
const toast = useToast();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.item?.cover_thumb_path));
const fullCoverUrl = computed(
  () => resolveAssetUrl(props.item?.cover_path) ?? thumbUrl.value,
);
const statusMeta = computed(() =>
  props.item ? getMediaStatusMeta(props.item.status) : null,
);
const subtypeMeta = computed(() =>
  props.item ? getMediaSubtypeMeta(props.item.subtype) : null,
);
const detailRows = computed(() =>
  props.item ? getMediaDetailRows(props.item) : [],
);
const resolvedTags = computed<Tag[]>(() =>
  (props.item?.tag_ids ?? [])
    .map((id) => core.tagMap.get(id))
    .filter((t): t is Tag => t !== undefined),
);

async function handleOpenLink(url: string) {
  try {
    await openExternalUrl(url);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo abrir el enlace",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  }
}

function handleTagClick(tagId: string) {
  emit("tagClick", tagId);
  emit("update:visible", false);
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    dismissable-mask
    :header="item?.title || 'Ficha Media'"
    class="w-full max-w-4xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div
      v-if="item"
      class="grid grid-cols-1 gap-5 md:grid-cols-[280px_1fr] lg:grid-cols-[320px_1fr]"
    >
      <!-- Left Column: Full Adaptive Cover + Actions -->
      <div class="flex flex-col gap-3">
        <div
          class="flex min-h-[220px] max-h-[420px] w-full items-center justify-center overflow-hidden rounded-xl border border-surface-200 bg-surface-100 p-2 dark:border-surface-800 dark:bg-surface-950/80"
        >
          <img
            v-if="thumbUrl"
            :src="thumbUrl"
            :alt="item.title"
            class="mx-auto max-h-[404px] max-w-full cursor-zoom-in rounded-lg object-contain"
            @click="fullCoverUrl && emit('previewCover', fullCoverUrl, item.title)"
          />
          <Film v-else class="h-12 w-12 text-surface-400" />
        </div>

        <div class="flex flex-col gap-1.5">
          <Button
            size="small"
            label="Editar"
            @click="emit('update:visible', false); emit('edit', item)"
          >
            <template #icon>
              <Pencil class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
          <Button
            size="small"
            severity="danger"
            outlined
            label="Mover a papelera"
            @click="emit('update:visible', false); emit('trash', item)"
          >
            <template #icon>
              <Trash2 class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>

      <!-- Right Column: Metadata, Synopsis, Links, Custom Fields, Notes -->
      <div class="flex min-w-0 flex-col gap-3.5 text-xs">
        <div class="flex flex-wrap items-center gap-1.5">
          <span
            v-if="statusMeta"
            :class="['rounded-full border px-2.5 py-0.5 text-xs font-medium', statusMeta.badgeClass]"
          >
            {{ statusMeta.label }}
          </span>
          <span
            v-if="subtypeMeta"
            :class="['inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium', subtypeMeta.badgeClass]"
          >
            <component :is="subtypeMeta.icon" class="h-3 w-3" />
            {{ subtypeMeta.label }}
          </span>
          <span class="rounded-full border border-surface-200 bg-surface-50 px-2.5 py-0.5 text-xs text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300">
            {{ [item.title_name, item.collection_name].filter(Boolean).join(" › ") }}
          </span>
        </div>

        <!-- Alt Titles -->
        <div
          v-if="item.alt_title_en || item.alt_title_jp || item.alt_title_romaji"
          class="grid grid-cols-1 gap-1.5 rounded-xl border border-surface-200 bg-surface-50 p-3 sm:grid-cols-2 dark:border-surface-800 dark:bg-surface-950/60"
        >
          <div v-if="item.alt_title_en">
            <span class="text-surface-400">EN:</span>
            <span class="ml-1.5 font-medium">{{ item.alt_title_en }}</span>
          </div>
          <div v-if="item.alt_title_jp">
            <span class="text-surface-400">JP:</span>
            <span class="ml-1.5 font-medium">{{ item.alt_title_jp }}</span>
          </div>
          <div v-if="item.alt_title_romaji">
            <span class="text-surface-400">Romaji:</span>
            <span class="ml-1.5 font-medium">{{ item.alt_title_romaji }}</span>
          </div>
        </div>

        <!-- Clickable Tags -->
        <div v-if="resolvedTags.length > 0" class="flex flex-wrap gap-1.5">
          <button
            v-for="tag in resolvedTags"
            :key="tag.id"
            type="button"
            class="cursor-pointer transition-transform hover:scale-105"
            @click="handleTagClick(tag.id)"
          >
            <TagBadge :tag="tag" size="md" show-multilingual-tooltip />
          </button>
        </div>

        <!-- Adaptive Details Grid -->
        <div v-if="detailRows.length > 0" class="grid grid-cols-2 gap-2 sm:grid-cols-3">
          <div
            v-for="row in detailRows"
            :key="row.label"
            class="rounded-lg border border-surface-200 bg-surface-50 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/60"
          >
            <p class="text-[10px] font-medium uppercase text-surface-400">{{ row.label }}</p>
            <p class="mt-0.5 font-medium text-surface-800 dark:text-surface-100">{{ row.value }}</p>
          </div>
        </div>

        <div v-if="item.synopsis" class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Sinopsis</p>
          <p class="whitespace-pre-line leading-relaxed text-surface-700 dark:text-surface-200">
            {{ item.synopsis }}
          </p>
        </div>

        <div v-if="item.links.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Enlaces externos</p>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="(lnk, idx) in item.links"
              :key="idx"
              type="button"
              class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-primary-500/30 bg-primary-500/10 px-2.5 py-1 text-xs font-medium text-primary-600 transition-colors hover:bg-primary-500/20 dark:text-primary-300"
              @click="handleOpenLink(lnk.url)"
            >
              <ExternalLinkIcon class="h-3 w-3" />
              {{ lnk.label || lnk.url }}
            </button>
          </div>
        </div>

        <div v-if="item.custom_fields.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">
            Campos personalizados
          </p>
          <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
            <div
              v-for="(cf, idx) in item.custom_fields"
              :key="idx"
              class="rounded-lg border border-surface-200 bg-surface-50 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/60"
            >
              <p class="text-[10px] font-medium uppercase text-surface-400">{{ cf.key }}</p>
              <p class="mt-0.5 break-words text-xs text-surface-800 dark:text-surface-100">{{ cf.value }}</p>
            </div>
          </div>
        </div>

        <div v-if="item.notes" class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Notas personales</p>
          <p class="whitespace-pre-line text-surface-600 dark:text-surface-300">{{ item.notes }}</p>
        </div>
      </div>
    </div>
  </Dialog>
</template>
