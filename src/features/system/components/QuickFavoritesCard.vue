<script setup lang="ts">
import { Code2, Star } from "@lucide/vue";

import type { QuickFavoriteDto } from "@/types/system";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { formatRelativeDateTime } from "@/shared/utils/formatters";

defineProps<{
  favorites: QuickFavoriteDto[];
}>();

const emit = defineEmits<{
  openSnippet: [snippetId: string];
}>();

const { resolveAssetUrl } = useAssetUrl();
</script>

<template>
  <section
    class="flex flex-col gap-3 rounded-xl border border-surface-200 bg-surface-0 p-4 dark:border-surface-800 dark:bg-surface-900"
  >
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <Star class="h-4 w-4 fill-amber-400 text-amber-400" />
        <h2 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
          Favoritos rápidos de Tech
        </h2>
      </div>
      <span class="text-[11px] text-surface-400">{{ favorites.length }}</span>
    </div>

    <p
      v-if="favorites.length === 0"
      class="py-6 text-center text-xs text-surface-400"
    >
      Marca snippets técnicos con ★ para acceder a ellos desde aquí en un clic.
    </p>

    <ul v-else class="divide-y divide-surface-100 dark:divide-surface-800/80">
      <li v-for="fav in favorites" :key="fav.snippet_id">
        <button
          type="button"
          class="flex w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-left transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
          @click="emit('openSnippet', fav.snippet_id)"
        >
          <div
            class="flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-surface-200 bg-surface-100 dark:border-surface-700 dark:bg-surface-950"
          >
            <img
              v-if="resolveAssetUrl(fav.thumb_path)"
              :src="resolveAssetUrl(fav.thumb_path)!"
              :alt="fav.title"
              class="h-full w-full object-contain"
              loading="lazy"
            />
            <Code2 v-else class="h-4 w-4 text-sky-500" />
          </div>

          <div class="min-w-0 flex-1">
            <p class="truncate text-xs font-semibold text-surface-900 dark:text-surface-100">
              {{ fav.title }}
            </p>
            <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
              {{ fav.context_label }}
            </p>
          </div>

          <span class="shrink-0 text-[11px] text-surface-400">
            {{ formatRelativeDateTime(fav.updated_at) }}
          </span>
        </button>
      </li>
    </ul>
  </section>
</template>
