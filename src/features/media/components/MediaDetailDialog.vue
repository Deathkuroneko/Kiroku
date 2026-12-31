<script setup lang="ts">
import { computed } from "vue";
import { useToast } from "primevue/usetoast";
import Dialog from "primevue/dialog";
import { ExternalLink as ExternalLinkIcon, Maximize2, X } from "@lucide/vue";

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

const altTitlesLine = computed(() => {
  if (!props.item) return [];
  const parts: { label: string; value: string }[] = [];
  if (props.item.alt_title_en) parts.push({ label: "EN", value: props.item.alt_title_en });
  if (props.item.alt_title_jp) parts.push({ label: "JP", value: props.item.alt_title_jp });
  if (props.item.alt_title_romaji) {
    parts.push({ label: "Romaji", value: props.item.alt_title_romaji });
  }
  return parts;
});

const locationLabel = computed(() => {
  if (!props.item) return "";
  return [props.item.title_name, props.item.collection_name].filter(Boolean).join(" › ");
});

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
    :show-header="false"
    class="w-[92vw] max-w-6xl overflow-hidden"
    content-class="!p-0"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div
      v-if="item"
      class="relative grid max-h-[88vh] grid-cols-1 overflow-hidden bg-surface-0 md:grid-cols-[minmax(280px,38%)_1fr] dark:bg-surface-900"
    >
      <!-- Clean Accessible Close Button -->
      <button
        type="button"
        aria-label="Cerrar"
        title="Cerrar"
        class="absolute top-3 right-3 z-20 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full border border-surface-300/80 bg-surface-0/90 text-surface-700 shadow-xs backdrop-blur-xs transition-colors hover:bg-surface-100 hover:text-surface-950 dark:border-surface-700 dark:bg-surface-900/90 dark:text-surface-200 dark:hover:bg-surface-800"
        @click="emit('update:visible', false)"
      >
        <X class="h-4 w-4" :stroke-width="2" />
      </button>

      <!-- Left Column (~38%): Full-Bleed Poster Cover -->
      <div
        class="group/cover relative flex h-72 w-full items-center justify-center overflow-hidden bg-surface-950 md:h-auto md:min-h-[480px]"
      >
        <template v-if="thumbUrl">
          <img
            :src="fullCoverUrl || thumbUrl"
            :alt="item.title"
            class="h-full w-full cursor-zoom-in object-cover transition-transform duration-300 group-hover/cover:scale-[1.02]"
            @click="fullCoverUrl && emit('previewCover', fullCoverUrl, item.title)"
          />
          <button
            type="button"
            class="pointer-events-none absolute right-3 bottom-3 inline-flex items-center gap-1 rounded-full border border-white/20 bg-black/70 px-2.5 py-1 text-[11px] font-medium text-white opacity-0 backdrop-blur-xs transition-opacity group-hover/cover:opacity-100"
          >
            <Maximize2 class="h-3 w-3" />
            <span>Ampliar</span>
          </button>
        </template>
        <component
          :is="subtypeMeta?.icon"
          v-else-if="subtypeMeta"
          class="h-16 w-16 text-surface-600"
          :stroke-width="1.5"
        />
      </div>

      <!-- Right Column (~62%): Scrollable Read-Only Info -->
      <div class="flex min-w-0 select-text flex-col gap-4 overflow-y-auto p-6 pr-12 text-xs">
        <!-- Title & Alt Titles -->
        <div class="space-y-1.5">
          <h2 class="text-2xl font-bold leading-tight tracking-tight text-surface-900 dark:text-surface-50">
            {{ item.title }}
          </h2>

          <div
            v-if="altTitlesLine.length > 0"
            class="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-surface-500 dark:text-surface-400"
          >
            <span v-for="alt in altTitlesLine" :key="alt.label">
              <span class="font-semibold text-surface-400 dark:text-surface-500">{{ alt.label }}:</span>
              {{ alt.value }}
            </span>
          </div>
        </div>

        <!-- Status + Subtype + Location -->
        <div class="flex flex-wrap items-center gap-2">
          <span
            v-if="statusMeta"
            :class="[
              'inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-semibold',
              statusMeta.badgeClass,
            ]"
          >
            <span :class="['h-2 w-2 rounded-full', statusMeta.accentBarClass]" />
            {{ statusMeta.label }}
          </span>

          <span
            v-if="subtypeMeta"
            :class="[
              'inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium',
              subtypeMeta.badgeClass,
            ]"
          >
            <component :is="subtypeMeta.icon" class="h-3 w-3" />
            {{ subtypeMeta.label }}
          </span>

          <span
            v-if="locationLabel"
            class="rounded-full border border-surface-200 bg-surface-50 px-2.5 py-0.5 text-xs text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300"
          >
            {{ locationLabel }}
          </span>
        </div>

        <!-- Colored Tags -->
        <div v-if="resolvedTags.length > 0" class="flex flex-wrap gap-1.5">
          <button
            v-for="tag in resolvedTags"
            :key="tag.id"
            type="button"
            class="cursor-pointer transition-transform hover:scale-105"
            title="Filtrar por este tag"
            @click="handleTagClick(tag.id)"
          >
            <TagBadge :tag="tag" size="md" show-multilingual-tooltip />
          </button>
        </div>

        <!-- SINOPSIS -->
        <section v-if="item.synopsis" class="space-y-1.5">
          <h3 class="text-[11px] font-bold tracking-wider text-surface-400 uppercase dark:text-surface-500">
            Sinopsis
          </h3>
          <p class="whitespace-pre-line text-sm leading-relaxed text-surface-700 dark:text-surface-200">
            {{ item.synopsis }}
          </p>
        </section>

        <!-- DETALLES -->
        <section
          v-if="detailRows.length > 0 || item.custom_fields.length > 0"
          class="space-y-2"
        >
          <h3 class="text-[11px] font-bold tracking-wider text-surface-400 uppercase dark:text-surface-500">
            Detalles
          </h3>
          <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
            <div
              v-for="row in detailRows"
              :key="row.label"
              class="rounded-lg border border-surface-200 bg-surface-50/80 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/60"
            >
              <p class="text-[10px] font-semibold tracking-wide text-surface-400 uppercase">
                {{ row.label }}
              </p>
              <p class="mt-0.5 text-xs font-medium text-surface-800 dark:text-surface-100">
                {{ row.value }}
              </p>
            </div>
            <div
              v-for="(cf, idx) in item.custom_fields"
              :key="`cf-${idx}`"
              class="rounded-lg border border-surface-200 bg-surface-50/80 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/60"
            >
              <p class="text-[10px] font-semibold tracking-wide text-surface-400 uppercase">
                {{ cf.key }}
              </p>
              <p class="mt-0.5 break-words text-xs font-medium text-surface-800 dark:text-surface-100">
                {{ cf.value }}
              </p>
            </div>
          </div>
        </section>

        <!-- ENLACES -->
        <section v-if="item.links.length > 0" class="space-y-1.5">
          <h3 class="text-[11px] font-bold tracking-wider text-surface-400 uppercase dark:text-surface-500">
            Enlaces
          </h3>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="(lnk, idx) in item.links"
              :key="idx"
              type="button"
              class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-primary-500/30 bg-primary-500/10 px-2.5 py-1 text-xs font-medium text-primary-600 transition-colors hover:bg-primary-500/20 dark:text-primary-300"
              @click="handleOpenLink(lnk.url)"
            >
              <ExternalLinkIcon class="h-3 w-3 shrink-0" />
              <span>{{ lnk.label || lnk.url }}</span>
            </button>
          </div>
        </section>

        <!-- NOTAS -->
        <section v-if="item.notes" class="space-y-1.5">
          <h3 class="text-[11px] font-bold tracking-wider text-surface-400 uppercase dark:text-surface-500">
            Notas
          </h3>
          <div
            class="rounded-r-lg border-l-3 border-primary-500 bg-primary-500/6 px-3.5 py-2.5 dark:bg-primary-400/10"
          >
            <p class="whitespace-pre-line text-xs leading-relaxed text-surface-700 dark:text-surface-200">
              {{ item.notes }}
            </p>
          </div>
        </section>
      </div>
    </div>
  </Dialog>
</template>
