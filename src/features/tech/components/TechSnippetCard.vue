<script setup lang="ts">
import { computed } from "vue";
import { useToast } from "primevue/usetoast";
import {
  ChevronDown,
  ChevronRight,
  Code2,
  ExternalLink,
  FileText,
  Image as ImageIcon,
  Pencil,
  Star,
  Trash2,
} from "@lucide/vue";

import type { TechSnippetDto } from "@/types/tech";
import { openExternalUrl } from "@/api";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import {
  parseComfyDescription,
  splitTextWithUrls,
} from "@/features/tech/utils/comfyMeta";
import TechBlockViewer from "@/features/tech/components/TechBlockViewer.vue";

const props = defineProps<{
  snippet: TechSnippetDto;
  showPathBadge: boolean;
  isHighlighted: boolean;
  isExpanded: boolean;
}>();

const emit = defineEmits<{
  toggleExpand: [snippetId: string];
  toggleFavorite: [snippetId: string];
  toggleBlockCollapse: [snippetId: string, blockId: string];
  edit: [snippet: TechSnippetDto];
  trash: [snippet: TechSnippetDto];
  previewImage: [src: string, caption: string];
}>();

const toast = useToast();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.snippet.cover_thumb_path));
const fullUrl = computed(
  () => resolveAssetUrl(props.snippet.cover_path) ?? thumbUrl.value,
);
const catStyle = computed(() => getTagColorStyle(props.snippet.category_color));

const comfyMeta = computed(() => parseComfyDescription(props.snippet.description));
const isImagePromptCard = computed(() =>
  Boolean(props.snippet.cover_thumb_path || comfyMeta.value.hasComfyMeta),
);
const hasCodeBlock = computed(() =>
  props.snippet.blocks.some((b) => b.block_type === "code"),
);
const extraSegments = computed(() => splitTextWithUrls(comfyMeta.value.extraText));
const blockCountLabel = computed(() => {
  const count = props.snippet.blocks.length;
  return count === 1 ? "1 bloque" : `${count} bloques`;
});

const pathLabel = computed(() =>
  [props.snippet.title_name, props.snippet.category_name, props.snippet.subtitle_name]
    .filter(Boolean)
    .join(" › "),
);

const comfyChips = computed(() => {
  const chips: { label: string; value: string }[] = [];
  if (comfyMeta.value.steps) chips.push({ label: "Pasos", value: comfyMeta.value.steps });
  if (comfyMeta.value.cfg) chips.push({ label: "CFG", value: comfyMeta.value.cfg });
  if (comfyMeta.value.sampler) chips.push({ label: "Sampler", value: comfyMeta.value.sampler });
  if (comfyMeta.value.scheduler) chips.push({ label: "Scheduler", value: comfyMeta.value.scheduler });
  if (comfyMeta.value.seed) chips.push({ label: "Seed", value: comfyMeta.value.seed });
  if (comfyMeta.value.clipSkip) chips.push({ label: "Clip Skip", value: comfyMeta.value.clipSkip });
  return chips;
});

async function handleOpenUrl(url: string) {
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
</script>

<template>
  <article
    :id="`tech-snippet-${snippet.id}`"
    :class="[
      'flex flex-col rounded-xl border bg-surface-0 transition-all dark:bg-surface-900',
      isHighlighted
        ? 'border-primary-500 ring-2 ring-primary-500/35'
        : 'border-surface-200 dark:border-surface-800',
    ]"
  >
    <!-- Compact Clickable Header -->
    <div
      role="button"
      tabindex="0"
      :aria-expanded="isExpanded"
      class="flex cursor-pointer items-start justify-between gap-3 rounded-xl p-3.5 transition-colors hover:bg-surface-50/70 dark:hover:bg-surface-800/40"
      @click="emit('toggleExpand', snippet.id)"
      @keydown.enter.self="emit('toggleExpand', snippet.id)"
      @keydown.space.self.prevent="emit('toggleExpand', snippet.id)"
    >
      <div class="flex min-w-0 flex-1 items-start gap-2.5">
        <button
          type="button"
          :title="snippet.is_favorite ? 'Quitar de favoritos' : 'Marcar como favorito'"
          class="mt-0.5 shrink-0 cursor-pointer rounded-md p-1 text-surface-400 transition-colors hover:bg-surface-100 hover:text-amber-500 dark:hover:bg-surface-800"
          @click.stop="emit('toggleFavorite', snippet.id)"
        >
          <Star
            :class="[
              'h-4 w-4',
              snippet.is_favorite ? 'fill-amber-400 text-amber-400' : '',
            ]"
          />
        </button>

        <div class="min-w-0 flex-1">
          <div class="flex flex-wrap items-center gap-1.5">
            <!-- Card Type Indicator -->
            <span
              :class="[
                'inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 text-[10px] font-medium',
                isImagePromptCard
                  ? 'border-violet-500/30 bg-violet-500/10 text-violet-700 dark:text-violet-300'
                  : 'border-sky-500/25 bg-sky-500/10 text-sky-700 dark:text-sky-300',
              ]"
            >
              <ImageIcon v-if="isImagePromptCard" class="h-3 w-3 shrink-0" />
              <Code2 v-else-if="hasCodeBlock" class="h-3 w-3 shrink-0" />
              <FileText v-else class="h-3 w-3 shrink-0" />
              <span>{{ isImagePromptCard ? "Imagen / Prompt" : "Info / Código" }}</span>
            </span>

            <h3 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
              {{ snippet.title }}
            </h3>

            <span
              v-if="showPathBadge"
              :class="[
                'inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[10px] font-medium',
                catStyle.badgeClass,
              ]"
            >
              <span :class="['h-1.5 w-1.5 rounded-full', catStyle.dotClass]" />
              {{ pathLabel }}
            </span>

            <span
              v-if="snippet.blocks.length > 0"
              class="rounded-full bg-surface-100 px-2 py-0.5 text-[10px] font-medium text-surface-500 dark:bg-surface-800 dark:text-surface-400"
            >
              {{ blockCountLabel }}
            </span>
          </div>

          <!-- ComfyUI Parameter Chips (visible even when collapsed) -->
          <div v-if="comfyChips.length > 0" class="mt-1.5 flex flex-wrap items-center gap-1.5">
            <span
              v-for="chip in comfyChips"
              :key="chip.label"
              class="inline-flex items-center gap-1 rounded-md border border-surface-200 bg-surface-50 px-2 py-0.5 text-[11px] dark:border-surface-700 dark:bg-surface-800/80"
            >
              <span class="font-medium text-surface-500 dark:text-surface-400">{{ chip.label }}:</span>
              <span class="font-mono font-semibold text-surface-800 dark:text-surface-100">{{ chip.value }}</span>
            </span>
          </div>

          <!-- Extra Description Text & Clickable External URLs -->
          <p
            v-if="extraSegments.length > 0"
            class="mt-1.5 whitespace-pre-line break-words text-xs text-surface-600 dark:text-surface-300"
          >
            <template v-for="(seg, idx) in extraSegments" :key="idx">
              <a
                v-if="seg.type === 'url'"
                :href="seg.value"
                class="inline-flex items-center gap-1 break-all font-medium text-primary-600 underline decoration-primary-500/40 underline-offset-2 hover:text-primary-500 dark:text-primary-400 dark:hover:text-primary-300"
                @click.stop.prevent="handleOpenUrl(seg.value)"
              >
                <span>{{ seg.value }}</span>
                <ExternalLink class="inline h-3 w-3 shrink-0" />
              </a>
              <span v-else>{{ seg.value }}</span>
            </template>
          </p>
        </div>
      </div>

      <!-- Optional AVIF Thumbnail + Quick Actions + Chevron -->
      <div class="flex shrink-0 items-center gap-2">
        <button
          v-if="thumbUrl"
          type="button"
          title="Ampliar imagen en HD"
          class="h-14 w-20 cursor-zoom-in overflow-hidden rounded-lg border border-surface-200 bg-surface-100 p-0.5 transition-transform hover:scale-105 dark:border-surface-700 dark:bg-surface-950"
          @click.stop="fullUrl && emit('previewImage', fullUrl, snippet.title)"
        >
          <img :src="thumbUrl" :alt="snippet.title" class="h-full w-full object-contain" loading="lazy" />
        </button>

        <div class="flex items-center gap-1.5">
          <button
            type="button"
            aria-label="Editar snippet"
            title="Editar"
            class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-surface-200 bg-surface-100/80 text-surface-700 transition-colors hover:border-surface-300 hover:bg-surface-200/80 hover:text-surface-900 dark:border-surface-700/80 dark:bg-surface-800/80 dark:text-surface-200 dark:hover:border-surface-600 dark:hover:bg-surface-700"
            @click.stop="emit('edit', snippet)"
          >
            <Pencil :size="16" />
          </button>
          <button
            type="button"
            aria-label="Mover a papelera"
            title="Mover a papelera"
            class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-surface-200 bg-surface-100/80 text-surface-700 transition-colors hover:border-rose-300 hover:bg-rose-500/12 hover:text-rose-600 dark:border-surface-700/80 dark:bg-surface-800/80 dark:text-surface-200 dark:hover:border-rose-500/40 dark:hover:bg-rose-500/15 dark:hover:text-rose-400"
            @click.stop="emit('trash', snippet)"
          >
            <Trash2 :size="16" />
          </button>
          <span
            class="flex h-8 w-8 items-center justify-center rounded-lg border border-surface-200 bg-surface-100/80 text-surface-700 transition-colors dark:border-surface-700/80 dark:bg-surface-800/80 dark:text-surface-200"
            :title="isExpanded ? 'Contraer bloques' : 'Expandir bloques'"
          >
            <ChevronDown v-if="isExpanded" :size="16" />
            <ChevronRight v-else :size="16" />
          </span>
        </div>
      </div>
    </div>

    <!-- Collapsible Blocks Body -->
    <div
      v-if="isExpanded && snippet.blocks.length > 0"
      class="flex flex-col gap-2 border-t border-surface-100 px-3.5 pt-3 pb-3.5 dark:border-surface-800/80"
    >
      <TechBlockViewer
        v-for="block in snippet.blocks"
        :key="block.id"
        :block="block"
        @toggle-collapse="(bid) => emit('toggleBlockCollapse', snippet.id, bid)"
      />
    </div>
  </article>
</template>
