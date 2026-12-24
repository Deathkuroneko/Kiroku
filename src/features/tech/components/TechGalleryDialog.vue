<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useEventListener } from "@vueuse/core";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import { ArrowRight, ChevronLeft, ChevronRight, X } from "@lucide/vue";

import type { TechGalleryItem } from "@/types/tech";
import { useTechStore } from "@/stores/useTechStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { getTagColorStyle } from "@/shared/constants/tagColors";

const props = defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
  goToSnippet: [snippetId: string];
}>();

const tech = useTechStore();
const { resolveAssetUrl } = useAssetUrl();

const activeIndex = ref<number | null>(null);

const activeItem = computed<TechGalleryItem | null>(() =>
  activeIndex.value !== null ? tech.galleryItems[activeIndex.value] ?? null : null,
);

watch(
  () => props.visible,
  (open) => {
    if (open) {
      activeIndex.value = null;
      void tech.fetchGallery();
    }
  },
);

function step(delta: -1 | 1) {
  if (activeIndex.value === null || tech.galleryItems.length === 0) return;
  const len = tech.galleryItems.length;
  activeIndex.value = (activeIndex.value + delta + len) % len;
}

function goToActiveSnippet(snippetId: string) {
  activeIndex.value = null;
  emit("update:visible", false);
  emit("goToSnippet", snippetId);
}

useEventListener(
  window,
  "keydown",
  (event: KeyboardEvent) => {
    if (activeIndex.value === null) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopImmediatePropagation();
      activeIndex.value = null;
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      step(-1);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      step(1);
    }
  },
  { capture: true },
);
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    dismissable-mask
    :close-on-escape="activeIndex === null"
    :header="`Galería Tech (${tech.galleryItems.length})`"
    class="w-full max-w-5xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div
      v-if="tech.galleryItems.length === 0"
      class="py-12 text-center text-xs text-surface-500 dark:text-surface-400"
    >
      Aún no hay snippets técnicos con imagen adjunta.
    </div>

    <div v-else class="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4">
      <article
        v-for="(item, idx) in tech.galleryItems"
        :key="item.snippet_id"
        role="button"
        tabindex="0"
        class="group flex cursor-pointer flex-col overflow-hidden rounded-xl border border-surface-200 bg-surface-0 transition-all hover:border-primary-500/60 dark:border-surface-800 dark:bg-surface-900"
        @click="activeIndex = idx"
      >
        <div
          class="flex h-36 w-full items-center justify-center overflow-hidden border-b border-surface-200 bg-surface-100 p-1 dark:border-surface-800 dark:bg-surface-950"
        >
          <img
            v-if="resolveAssetUrl(item.thumb_path)"
            :src="resolveAssetUrl(item.thumb_path)!"
            :alt="item.snippet_title"
            class="h-full w-full object-contain transition-transform duration-200 group-hover:scale-105"
            loading="lazy"
          />
        </div>
        <div class="flex flex-col gap-1 p-2.5">
          <p class="truncate text-xs font-semibold text-surface-900 dark:text-surface-100">
            {{ item.snippet_title }}
          </p>
          <span
            :class="[
              'inline-flex w-fit max-w-full items-center gap-1 rounded-full border px-1.5 py-0.5 text-[10px]',
              getTagColorStyle(item.category_color).badgeClass,
            ]"
          >
            <span class="truncate">{{ [item.title_name, item.category_name].filter(Boolean).join(" › ") }}</span>
          </span>
        </div>
      </article>
    </div>

    <!-- Fullscreen Gallery Preview Overlay with Arrow Navigation -->
    <Teleport to="body">
      <div
        v-if="activeItem"
        class="fixed inset-0 z-[9999] flex flex-col items-center justify-center bg-black/90 p-6 backdrop-blur-xs"
        @click.self="activeIndex = null"
      >
        <Button
          rounded
          severity="secondary"
          class="!fixed top-4 right-4 !bg-surface-900/80 !text-white"
          @click="activeIndex = null"
        >
          <template #icon>
            <X class="h-4 w-4" />
          </template>
        </Button>

        <div class="flex w-full max-w-6xl items-center justify-center gap-3">
          <Button
            v-if="tech.galleryItems.length > 1"
            rounded
            severity="secondary"
            class="shrink-0 !bg-surface-900/80 !text-white"
            @click="step(-1)"
          >
            <template #icon>
              <ChevronLeft class="h-5 w-5" />
            </template>
          </Button>

          <img
            :src="resolveAssetUrl(activeItem.cover_path) ?? resolveAssetUrl(activeItem.thumb_path) ?? ''"
            :alt="activeItem.snippet_title"
            class="max-h-[78vh] max-w-[82vw] rounded-lg object-contain shadow-2xl"
          />

          <Button
            v-if="tech.galleryItems.length > 1"
            rounded
            severity="secondary"
            class="shrink-0 !bg-surface-900/80 !text-white"
            @click="step(1)"
          >
            <template #icon>
              <ChevronRight class="h-5 w-5" />
            </template>
          </Button>
        </div>

        <div class="mt-4 flex flex-wrap items-center justify-center gap-3 rounded-xl bg-surface-900/90 px-4 py-2.5 text-xs text-surface-100">
          <div>
            <p class="font-semibold">{{ activeItem.snippet_title }}</p>
            <p class="text-[11px] text-surface-400">
              {{ [activeItem.title_name, activeItem.category_name, activeItem.subtitle_name].filter(Boolean).join(" › ") }}
              <span v-if="activeItem.description"> — {{ activeItem.description }}</span>
            </p>
          </div>
          <Button
            size="small"
            label="Ir al snippet"
            @click="goToActiveSnippet(activeItem.snippet_id)"
          >
            <template #icon>
              <ArrowRight class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>
    </Teleport>
  </Dialog>
</template>
