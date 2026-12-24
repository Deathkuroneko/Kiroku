<script setup lang="ts">
import { computed } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import {
  AlertTriangle,
  ChevronDown,
  ChevronRight,
  ExternalLink as ExternalLinkIcon,
  Pencil,
  ShieldCheck,
  Star,
  Trash2,
} from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { VaultItemDto } from "@/types/vault";
import { openExternalUrl } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import TagBadge from "@/shared/components/TagBadge.vue";
import VaultFilePanel from "@/features/vault/components/VaultFilePanel.vue";
import {
  getExecutionMeta,
  getStatusMeta,
  getStorageMeta,
} from "@/features/vault/constants/vaultOptions";

const props = defineProps<{
  item: VaultItemDto;
  rowNumber: number;
  isExpanded: boolean;
  isHighlighted: boolean;
  isMissingLocal: boolean;
}>();

const emit = defineEmits<{
  toggle: [id: string];
  edit: [item: VaultItemDto];
  trash: [item: VaultItemDto];
  previewCover: [src: string, caption: string];
  tagClick: [tagId: string];
}>();

const core = useCoreStore();
const toast = useToast();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.item.cover_thumb_path));
const fullCoverUrl = computed(
  () => resolveAssetUrl(props.item.cover_path) ?? thumbUrl.value,
);

const statusMeta = computed(() => getStatusMeta(props.item.status));
const execMeta = computed(() => getExecutionMeta(props.item.execution_type));
const storageMeta = computed(() => getStorageMeta(props.item.storage_status));

const resolvedTags = computed<Tag[]>(() =>
  props.item.tag_ids
    .map((id) => core.tagMap.get(id))
    .filter((t): t is Tag => t !== undefined),
);

const subtleAlt = computed(
  () => props.item.alt_title_en || props.item.alt_title_romaji || props.item.alt_title_jp,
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
</script>

<template>
  <article
    :class="[
      'overflow-hidden rounded-xl border bg-surface-0 transition-colors dark:bg-surface-900',
      isHighlighted
        ? 'border-primary-500 ring-2 ring-primary-500/30'
        : 'border-surface-200 dark:border-surface-800',
    ]"
  >
    <!-- Compact Full-Width Collapsed Row Header -->
    <div
      role="button"
      tabindex="0"
      class="flex w-full cursor-pointer items-center gap-3 px-3.5 py-2.5 text-left transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
      @click="emit('toggle', item.id)"
      @keydown.enter.prevent="emit('toggle', item.id)"
      @keydown.space.prevent="emit('toggle', item.id)"
    >
      <span class="w-6 shrink-0 text-right font-mono text-[11px] text-surface-400">
        {{ rowNumber }}
      </span>

      <!-- Adaptive Uncropped Mini AVIF Cover -->
      <div
        class="flex h-16 w-24 min-w-[68px] max-w-[116px] shrink-0 items-center justify-center overflow-hidden rounded-md border border-surface-200 bg-surface-100 p-0.5 dark:border-surface-700 dark:bg-surface-900/70"
      >
        <img
          v-if="thumbUrl"
          :src="thumbUrl"
          :alt="item.title"
          class="h-full w-full object-contain"
          loading="lazy"
        />
        <ShieldCheck v-else class="h-5 w-5 text-surface-400 dark:text-surface-500" />
      </div>

      <!-- Main Info -->
      <div class="flex min-w-0 flex-1 flex-col gap-1">
        <div class="flex flex-wrap items-center gap-1.5">
          <h3 class="truncate text-sm font-semibold text-surface-900 dark:text-surface-100">
            {{ item.title }}
          </h3>
          <span
            v-if="item.version_label"
            class="rounded border border-surface-300 bg-surface-100 px-1.5 py-0.5 font-mono text-[10px] font-medium text-surface-700 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300"
          >
            {{ item.version_label }}
          </span>
          <span
            v-if="item.rating"
            class="inline-flex items-center gap-0.5 text-[11px] font-semibold text-amber-500"
          >
            <Star class="h-3 w-3 fill-amber-400 text-amber-400" />
            {{ item.rating }}
          </span>
        </div>

        <p v-if="subtleAlt" class="truncate text-xs text-surface-500 dark:text-surface-400">
          {{ subtleAlt }}
        </p>

        <div class="flex flex-wrap items-center gap-1.5">
          <span :class="['rounded-full border px-2 py-0.5 text-[10px] font-medium', statusMeta.badgeClass]">
            {{ statusMeta.label }}
          </span>
          <span :class="['rounded-full border px-2 py-0.5 text-[10px] font-medium', execMeta.badgeClass]">
            {{ execMeta.label }}
          </span>
          <span :class="['rounded-full border px-2 py-0.5 text-[10px] font-medium', storageMeta.badgeClass]">
            {{ storageMeta.label }}
          </span>
          <span
            v-if="item.file_ext"
            class="rounded border border-surface-200 bg-surface-50 px-1.5 py-0.5 font-mono text-[10px] text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300"
          >
            {{ item.file_ext }}
          </span>
          <span
            v-if="isMissingLocal"
            class="inline-flex items-center gap-1 rounded-full border border-amber-500/40 bg-amber-500/15 px-2 py-0.5 text-[10px] font-medium text-amber-700 dark:text-amber-300"
          >
            <AlertTriangle class="h-3 w-3" />
            Sin archivo PC
          </span>

          <TagBadge
            v-for="tag in resolvedTags.slice(0, 4)"
            :key="tag.id"
            :tag="tag"
            size="sm"
            show-multilingual-tooltip
          />
          <span
            v-if="resolvedTags.length > 4"
            class="text-[10px] font-medium text-surface-400"
          >
            +{{ resolvedTags.length - 4 }}
          </span>
        </div>
      </div>

      <div class="flex shrink-0 items-center gap-1.5">
        <button
          type="button"
          aria-label="Editar registro"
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
          :title="isExpanded ? 'Contraer detalles' : 'Expandir detalles'"
        >
          <ChevronDown v-if="isExpanded" :size="16" />
          <ChevronRight v-else :size="16" />
        </span>
      </div>
    </div>

    <!-- Inline Expanded Detail (v-if for performance) -->
    <div
      v-if="isExpanded"
      class="grid grid-cols-1 gap-5 border-t border-surface-200 bg-surface-50/40 p-4 md:grid-cols-[300px_1fr] lg:grid-cols-[340px_1fr] dark:border-surface-800 dark:bg-surface-950/35"
    >
      <!-- Left Column: Adaptive Uncropped Cover + Rating + Quick Actions -->
      <div class="flex flex-col gap-3">
        <div
          class="flex min-h-[180px] max-h-[320px] w-full items-center justify-center overflow-hidden rounded-xl border border-surface-200 bg-surface-100 p-1.5 dark:border-surface-800 dark:bg-surface-900/80"
        >
          <img
            v-if="thumbUrl"
            :src="thumbUrl"
            :alt="item.title"
            class="mx-auto max-h-[308px] max-w-full cursor-zoom-in rounded-lg object-contain"
            @click="fullCoverUrl && emit('previewCover', fullCoverUrl, item.title)"
          />
          <ShieldCheck v-else class="h-10 w-10 text-surface-400" />
        </div>

        <div
          v-if="item.rating"
          class="flex items-center justify-center gap-1.5 rounded-lg border border-amber-500/30 bg-amber-500/10 py-1.5 text-xs font-semibold text-amber-600 dark:text-amber-300"
        >
          <Star class="h-3.5 w-3.5 fill-amber-400 text-amber-400" />
          {{ item.rating }} / 10
        </div>

        <div class="flex flex-col gap-1.5">
          <Button size="small" label="Editar" @click="emit('edit', item)">
            <template #icon>
              <Pencil class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
          <Button
            size="small"
            severity="danger"
            outlined
            label="Mover a papelera"
            @click="emit('trash', item)"
          >
            <template #icon>
              <Trash2 class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>

      <!-- Right Column: Metadata, File Panel, Links, Custom Fields, Full Tags -->
      <div class="flex min-w-0 flex-col gap-3.5 text-xs">
        <!-- Alt Titles & Aliases -->
        <div
          v-if="item.alt_title_en || item.alt_title_jp || item.alt_title_romaji || item.aliases_text"
          class="grid grid-cols-1 gap-1.5 rounded-xl border border-surface-200 bg-surface-0 p-3 sm:grid-cols-2 dark:border-surface-800 dark:bg-surface-900"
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
          <div v-if="item.aliases_text">
            <span class="text-surface-400">Alias:</span>
            <span class="ml-1.5 text-surface-600 dark:text-surface-300">{{ item.aliases_text }}</span>
          </div>
        </div>

        <div v-if="item.description" class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Descripción</p>
          <p class="whitespace-pre-line text-surface-700 dark:text-surface-200">{{ item.description }}</p>
        </div>

        <div v-if="item.notes" class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Notas personales</p>
          <p class="whitespace-pre-line text-surface-600 dark:text-surface-300">{{ item.notes }}</p>
        </div>

        <VaultFilePanel :item="item" :is-missing-local="isMissingLocal" />

        <!-- External Links -->
        <div v-if="item.links.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Enlaces</p>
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

        <!-- Custom Fields Grid -->
        <div v-if="item.custom_fields.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">
            Campos personalizados
          </p>
          <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
            <div
              v-for="(cf, idx) in item.custom_fields"
              :key="idx"
              class="rounded-lg border border-surface-200 bg-surface-0 px-3 py-2 dark:border-surface-800 dark:bg-surface-900"
            >
              <p class="text-[10px] font-medium uppercase text-surface-400">{{ cf.key }}</p>
              <p class="mt-0.5 break-words text-xs text-surface-800 dark:text-surface-100">
                {{ cf.value }}
              </p>
            </div>
          </div>
        </div>

        <!-- All Clickable Tags -->
        <div v-if="resolvedTags.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">
            Tags (clic para filtrar)
          </p>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="tag in resolvedTags"
              :key="tag.id"
              type="button"
              class="cursor-pointer transition-transform hover:scale-105"
              @click="emit('tagClick', tag.id)"
            >
              <TagBadge :tag="tag" size="md" show-multilingual-tooltip />
            </button>
          </div>
        </div>
      </div>
    </div>
  </article>
</template>
