<script setup lang="ts">
import { Clock, Code2, Film, Link2, NotebookPen, ShieldCheck } from "@lucide/vue";

import type { RecentActivityItemDto } from "@/types/system";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { formatRelativeDateTime } from "@/shared/utils/formatters";
import { getModuleBadgeMeta } from "@/shared/utils/searchPreview";

defineProps<{
  items: RecentActivityItemDto[];
}>();

const emit = defineEmits<{
  openItem: [item: RecentActivityItemDto];
}>();

const { resolveAssetUrl } = useAssetUrl();

function moduleIcon(mod: string) {
  if (mod === "tech") return Code2;
  if (mod === "media") return Film;
  if (mod === "links") return Link2;
  if (mod === "notes") return NotebookPen;
  return ShieldCheck;
}
</script>

<template>
  <section
    class="flex flex-col gap-3 rounded-xl border border-surface-200 bg-surface-0 p-4 dark:border-surface-800 dark:bg-surface-900"
  >
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <Clock class="h-4 w-4 text-primary-500" />
        <h2 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
          Actividad reciente
        </h2>
      </div>
      <span class="text-[11px] text-surface-400">Últimos {{ items.length }}</span>
    </div>

    <p
      v-if="items.length === 0"
      class="py-8 text-center text-xs text-surface-400"
    >
      Todavía no hay registros activos en tu biblioteca.
    </p>

    <ul v-else class="divide-y divide-surface-100 dark:divide-surface-800/80">
      <li v-for="item in items" :key="`${item.module}:${item.entity_id}`">
        <button
          type="button"
          class="flex w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-left transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
          @click="emit('openItem', item)"
        >
          <div
            class="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-surface-200 bg-surface-100 dark:border-surface-700 dark:bg-surface-950"
          >
            <img
              v-if="resolveAssetUrl(item.thumb_path)"
              :src="resolveAssetUrl(item.thumb_path)!"
              :alt="item.title"
              class="h-full w-full object-contain"
              loading="lazy"
            />
            <component
              :is="moduleIcon(item.module)"
              v-else
              class="h-4 w-4 text-surface-400"
            />
          </div>

          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-1.5">
              <span class="truncate text-xs font-semibold text-surface-900 dark:text-surface-100">
                {{ item.title }}
              </span>
              <span
                :class="[
                  'shrink-0 rounded-full border px-1.5 py-0.5 text-[10px] font-semibold uppercase',
                  getModuleBadgeMeta(item.module).badgeClass,
                ]"
              >
                {{ getModuleBadgeMeta(item.module).label }}
              </span>
            </div>
            <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
              {{ item.context_label || "Sin contexto" }}
            </p>
          </div>

          <span class="shrink-0 text-[11px] text-surface-400">
            {{ formatRelativeDateTime(item.updated_at) }}
          </span>
        </button>
      </li>
    </ul>
  </section>
</template>
