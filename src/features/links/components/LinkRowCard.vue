<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import {
  Copy,
  ExternalLink,
  Folder,
  Pencil,
  Star,
  Trash2,
} from "@lucide/vue";

import type { LinkItemDto } from "@/types/links";
import { isTauriRuntime, openExternalUrl } from "@/api";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import TagBadge from "@/shared/components/TagBadge.vue";

const props = defineProps<{
  item: LinkItemDto;
  highlighted: boolean;
}>();

const emit = defineEmits<{
  toggleFavorite: [item: LinkItemDto];
  edit: [item: LinkItemDto];
  delete: [item: LinkItemDto];
}>();

const toast = useToast();
const rowEl = ref<HTMLElement | null>(null);

watch(
  () => props.highlighted,
  (active) => {
    if (active) {
      rowEl.value?.scrollIntoView({ behavior: "smooth", block: "center" });
    }
  },
  { immediate: true },
);

const parsedUrl = computed(() => {
  try {
    const u = new URL(props.item.url);
    const tail = `${u.pathname === "/" ? "" : u.pathname}${u.search}`;
    return { host: u.host, tail };
  } catch {
    return { host: props.item.url, tail: "" };
  }
});

const folderBadgeClass = computed(() => {
  if (props.item.folder_color) {
    return getTagColorStyle(props.item.folder_color).badgeClass;
  }
  return "border-surface-300/80 bg-surface-100 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300";
});

async function handleOpenUrl() {
  try {
    if (isTauriRuntime()) {
      await openExternalUrl(props.item.url);
    } else {
      window.open(props.item.url, "_blank", "noopener,noreferrer");
    }
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo abrir el enlace",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  }
}

async function handleCopyUrl() {
  try {
    await navigator.clipboard.writeText(props.item.url);
    toast.add({
      severity: "success",
      summary: "URL copiada",
      detail: parsedUrl.value.host,
      life: 2000,
    });
  } catch {
    toast.add({
      severity: "warn",
      summary: "No se pudo copiar",
      detail: "Copia manualmente la dirección desde el botón Editar.",
      life: 3000,
    });
  }
}
</script>

<template>
  <article
    ref="rowEl"
    :class="[
      'flex flex-col gap-2 rounded-xl border px-3.5 py-2.5 transition-all sm:flex-row sm:items-start sm:justify-between',
      highlighted
        ? 'border-primary-500 bg-primary-500/8 ring-2 ring-primary-500/35 dark:border-primary-400 dark:bg-primary-400/12'
        : 'border-surface-200 bg-surface-0 hover:border-surface-300 dark:border-surface-800 dark:bg-surface-900 dark:hover:border-surface-700',
    ]"
  >
    <!-- Left Content -->
    <div class="min-w-0 flex-1 space-y-1">
      <div class="flex flex-wrap items-center gap-1.5">
        <button
          type="button"
          class="cursor-pointer rounded p-0.5 text-surface-400 transition-colors hover:text-amber-500"
          :aria-label="item.is_favorite ? 'Quitar de favoritos' : 'Marcar como favorito'"
          @click="emit('toggleFavorite', item)"
        >
          <Star
            :class="[
              'h-4 w-4',
              item.is_favorite ? 'fill-amber-400 text-amber-500' : 'text-surface-400',
            ]"
          />
        </button>

        <button
          type="button"
          class="min-w-0 cursor-pointer truncate text-left text-sm font-semibold text-surface-900 transition-colors hover:text-primary-600 hover:underline dark:text-surface-100 dark:hover:text-primary-300"
          :title="item.url"
          @click="handleOpenUrl"
        >
          {{ item.title }}
        </button>

        <span
          class="inline-flex shrink-0 items-center rounded-full border border-emerald-500/30 bg-emerald-500/10 px-2 py-0.5 text-[10px] font-semibold text-emerald-700 dark:border-emerald-400/30 dark:bg-emerald-400/12 dark:text-emerald-300"
        >
          {{ item.kind }}
        </span>

        <span
          v-if="item.folder_name"
          :class="[
            'inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-medium',
            folderBadgeClass,
          ]"
        >
          <Folder class="h-2.5 w-2.5 shrink-0" />
          {{ item.folder_name }}
        </span>
      </div>

      <!-- URL Line -->
      <p class="truncate font-mono text-[11px] text-surface-500 dark:text-surface-400">
        <span class="font-semibold text-surface-700 dark:text-surface-200">{{ parsedUrl.host }}</span>
        <span v-if="parsedUrl.tail">{{ parsedUrl.tail }}</span>
      </p>

      <!-- Optional Note -->
      <p
        v-if="item.notes"
        class="line-clamp-2 text-xs text-surface-600 dark:text-surface-300"
      >
        {{ item.notes }}
      </p>

      <!-- Tags -->
      <div v-if="item.tags.length > 0" class="flex flex-wrap items-center gap-1 pt-0.5">
        <TagBadge
          v-for="tag in item.tags"
          :key="tag.id"
          :tag="tag"
          size="sm"
          show-multilingual-tooltip
        />
      </div>
    </div>

    <!-- Right 1-Click Actions -->
    <div class="flex shrink-0 items-center gap-1.5 self-end sm:self-center">
      <button
        type="button"
        title="Abrir en navegador"
        aria-label="Abrir enlace"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:border-emerald-500/60 hover:bg-emerald-500/15 hover:text-emerald-700 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:border-emerald-400/60 dark:hover:bg-emerald-500/20 dark:hover:text-emerald-300"
        @click="handleOpenUrl"
      >
        <ExternalLink class="h-4 w-4" :stroke-width="2" />
      </button>

      <button
        type="button"
        title="Copiar URL"
        aria-label="Copiar URL"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:border-slate-400 hover:bg-slate-200/90 hover:text-slate-950 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:border-zinc-500 dark:hover:bg-zinc-700 dark:hover:text-white"
        @click="handleCopyUrl"
      >
        <Copy class="h-4 w-4" :stroke-width="2" />
      </button>

      <button
        type="button"
        title="Editar"
        aria-label="Editar recurso"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-slate-300/80 bg-slate-100/80 text-slate-700 transition-colors hover:border-slate-400 hover:bg-slate-200/90 hover:text-slate-950 dark:border-zinc-700/90 dark:bg-zinc-800/85 dark:text-zinc-200 dark:hover:border-zinc-500 dark:hover:bg-zinc-700 dark:hover:text-white"
        @click="emit('edit', item)"
      >
        <Pencil class="h-4 w-4" :stroke-width="2" />
      </button>

      <button
        type="button"
        title="Enviar a papelera"
        aria-label="Enviar a papelera"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-red-300/60 bg-red-50/70 text-red-600 transition-colors hover:border-red-500 hover:bg-red-600 hover:text-white dark:border-red-500/35 dark:bg-red-950/35 dark:text-red-400 dark:hover:border-red-500 dark:hover:bg-red-600 dark:hover:text-white"
        @click="emit('delete', item)"
      >
        <Trash2 class="h-4 w-4" :stroke-width="2" />
      </button>
    </div>
  </article>
</template>
