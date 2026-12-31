<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import { Loader2 } from "@lucide/vue";

import type { MediaItemDto } from "@/types/media";
import { useSearchStore } from "@/stores/useSearchStore";
import { useMediaStore } from "@/stores/useMediaStore";
import ImageLightbox from "@/shared/components/ImageLightbox.vue";
import SmartPaginator from "@/shared/components/SmartPaginator.vue";
import MediaTreePanel from "@/features/media/components/MediaTreePanel.vue";
import MediaToolbar from "@/features/media/components/MediaToolbar.vue";
import MediaCard from "@/features/media/components/MediaCard.vue";
import MediaListRow from "@/features/media/components/MediaListRow.vue";
import MediaDetailDialog from "@/features/media/components/MediaDetailDialog.vue";
import MediaFormDrawer from "@/features/media/components/MediaFormDrawer.vue";
import MediaTrashDialog from "@/features/media/components/MediaTrashDialog.vue";

const media = useMediaStore();
const searchStore = useSearchStore();
const toast = useToast();

const drawerOpen = ref(false);
const editingItem = ref<MediaItemDto | null>(null);
const detailOpen = ref(false);
const detailItem = ref<MediaItemDto | null>(null);
const trashOpen = ref(false);
const lightboxOpen = ref(false);
const lightboxSrc = ref<string | null>(null);
const lightboxCaption = ref("");

function openCreateItem() {
  editingItem.value = null;
  drawerOpen.value = true;
}

function openEditItem(item: MediaItemDto) {
  editingItem.value = item;
  drawerOpen.value = true;
}

function openDetail(item: MediaItemDto) {
  detailItem.value = item;
  detailOpen.value = true;
}

async function handleTrash(item: MediaItemDto) {
  try {
    await media.moveToTrash(item.id);
    if (detailItem.value?.id === item.id) {
      detailOpen.value = false;
      detailItem.value = null;
    }
    toast.add({
      severity: "info",
      summary: "Movida a la papelera",
      detail: item.title,
      life: 2800,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error moviendo a papelera",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

function openPreview(src: string, caption: string) {
  lightboxSrc.value = src;
  lightboxCaption.value = caption;
  lightboxOpen.value = true;
}

async function consumeSelectedEntity() {
  const selected = searchStore.selectedEntity;
  if (selected && selected.module === "media") {
    searchStore.selectedEntity = null;
    const found = await media.focusItemById(selected.entityId);
    if (found) {
      openDetail(found);
    }
  }
}

watch(
  () => searchStore.selectedEntity,
  () => {
    void consumeSelectedEntity();
  },
);

onMounted(async () => {
  await media.initMedia();
  await consumeSelectedEntity();
});
</script>

<template>
  <div class="flex h-full w-full gap-4">
    <!-- Left Collapsible Tree Panel -->
    <MediaTreePanel v-if="!media.treeCollapsed" />

    <!-- Right Full-Width Workspace -->
    <div class="flex min-w-0 flex-1 flex-col gap-4">
      <MediaToolbar @create-item="openCreateItem" @open-trash="trashOpen = true" />

      <div
        v-if="media.loading"
        class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-14 text-sm text-surface-500 dark:border-surface-800 dark:bg-surface-900"
      >
        <Loader2 class="h-4 w-4 animate-spin" />
        Cargando biblioteca Media...
      </div>

      <div
        v-else-if="media.items.length === 0"
        class="rounded-xl border border-surface-200 bg-surface-0 px-6 py-12 text-center text-xs text-surface-500 dark:border-surface-800 dark:bg-surface-900 dark:text-surface-400"
      >
        <template v-if="media.hasActiveFilters">
          No hay fichas que coincidan con los filtros seleccionados.
        </template>
        <template v-else-if="media.tree.length === 0">
          Crea una <strong>Biblioteca</strong> (y opcionalmente una <strong>Colección</strong>) en el panel izquierdo, o importa tus datos v1 desde Configuración.
        </template>
        <template v-else>
          Aún no hay fichas en este ámbito. Pulsa <strong>Nueva ficha</strong> para agregar una.
        </template>
      </div>

      <!-- Grid Mode -->
      <div
        v-else-if="media.viewMode === 'grid'"
        class="grid w-full grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5"
      >
        <MediaCard
          v-for="item in media.items"
          :key="item.id"
          :item="item"
          :is-highlighted="media.highlightedId === item.id"
          @select="openDetail"
          @edit="openEditItem"
          @trash="handleTrash"
        />
      </div>

      <!-- Compact List Mode -->
      <div v-else class="flex w-full flex-col gap-2">
        <MediaListRow
          v-for="item in media.items"
          :key="item.id"
          :item="item"
          :is-highlighted="media.highlightedId === item.id"
          @select="openDetail"
          @edit="openEditItem"
          @trash="handleTrash"
        />
      </div>

      <SmartPaginator
        v-if="media.total > 0"
        :total="media.total"
        :page="media.page"
        :page-size="media.pageSize"
        @update:page="(p) => media.fetchItems(p)"
        @update:page-size="(s) => media.setPageSize(s)"
      />
    </div>

    <MediaDetailDialog
      v-model:visible="detailOpen"
      :item="detailItem"
      @preview-cover="openPreview"
      @tag-click="media.toggleTagFilter"
    />
    <MediaFormDrawer v-model:visible="drawerOpen" :editing-item="editingItem" />
    <MediaTrashDialog v-model:visible="trashOpen" />
    <ImageLightbox
      v-model:visible="lightboxOpen"
      :src="lightboxSrc"
      :caption="lightboxCaption"
    />
  </div>
</template>
