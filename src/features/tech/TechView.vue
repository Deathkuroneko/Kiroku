<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import { ChevronDown, ChevronRight, Link2, Loader2 } from "@lucide/vue";

import type { TechSnippetDto } from "@/types/tech";
import { useSearchStore } from "@/stores/useSearchStore";
import { useTechStore } from "@/stores/useTechStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import ImageLightbox from "@/shared/components/ImageLightbox.vue";
import SmartPaginator from "@/shared/components/SmartPaginator.vue";
import TechTreePanel, {
  type TechNodeModalTarget,
} from "@/features/tech/components/TechTreePanel.vue";
import TechToolbar from "@/features/tech/components/TechToolbar.vue";
import TechSnippetCard from "@/features/tech/components/TechSnippetCard.vue";
import TechSnippetDrawer from "@/features/tech/components/TechSnippetDrawer.vue";
import TechNodeFormDialog from "@/features/tech/components/TechNodeFormDialog.vue";
import TechGalleryDialog from "@/features/tech/components/TechGalleryDialog.vue";
import TechTrashDialog from "@/features/tech/components/TechTrashDialog.vue";

const tech = useTechStore();
const searchStore = useSearchStore();
const toast = useToast();

const drawerOpen = ref(false);
const editingSnippet = ref<TechSnippetDto | null>(null);
const nodeModalOpen = ref(false);
const nodeModalTarget = ref<TechNodeModalTarget | null>(null);
const galleryOpen = ref(false);
const trashOpen = ref(false);
const assocExpanded = ref(true);
const lightboxOpen = ref(false);
const lightboxSrc = ref<string | null>(null);
const lightboxCaption = ref("");

function openCreateSnippet() {
  editingSnippet.value = null;
  drawerOpen.value = true;
}

function openEditSnippet(snip: TechSnippetDto) {
  editingSnippet.value = snip;
  drawerOpen.value = true;
}

function openNodeModal(target: TechNodeModalTarget) {
  nodeModalTarget.value = target;
  nodeModalOpen.value = true;
}

async function handleTrash(snip: TechSnippetDto) {
  try {
    await tech.moveToTrash(snip.id);
    toast.add({
      severity: "info",
      summary: "Snippet movido a papelera",
      detail: snip.title,
      life: 2600,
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

async function focusAndScrollToSnippet(snippetId: string) {
  await tech.focusSnippetById(snippetId);
  await nextTick();
  document
    .getElementById(`tech-snippet-${snippetId}`)
    ?.scrollIntoView({ behavior: "smooth", block: "center" });
}

async function consumeSelectedEntity() {
  const selected = searchStore.selectedEntity;
  if (selected && selected.module === "tech") {
    searchStore.selectedEntity = null;
    await focusAndScrollToSnippet(selected.entityId);
  }
}

watch(
  () => searchStore.selectedEntity,
  () => {
    void consumeSelectedEntity();
  },
);

onMounted(async () => {
  await tech.initTech();
  await consumeSelectedEntity();
});
</script>

<template>
  <div class="flex h-full w-full gap-4">
    <!-- Left Collapsible 3-Level Tree -->
    <TechTreePanel v-if="!tech.treeCollapsed" @open-node-modal="openNodeModal" />

    <!-- Right Full-Width Workspace -->
    <div class="flex min-w-0 flex-1 flex-col gap-3.5">
      <TechToolbar
        @create-snippet="openCreateSnippet"
        @open-gallery="galleryOpen = true"
        @open-trash="trashOpen = true"
      />

      <!-- Collapsible Cross-Subtitle Associations Banner -->
      <section
        v-if="tech.selectedSubtitleId && tech.associations.length > 0"
        class="rounded-xl border border-surface-200 bg-surface-0 px-3.5 py-2.5 dark:border-surface-800 dark:bg-surface-900"
      >
        <button
          type="button"
          class="flex w-full cursor-pointer items-center justify-between text-xs font-semibold text-surface-700 dark:text-surface-200"
          @click="assocExpanded = !assocExpanded"
        >
          <span class="flex items-center gap-1.5">
            <Link2 class="h-3.5 w-3.5 text-primary-500" />
            Asociaciones ({{ tech.associations.length }})
            <span class="font-normal text-surface-400">
              — {{ tech.activeSubtitleIsPrimary ? "temas vinculados" : "temas base asociados" }}
            </span>
          </span>
          <ChevronDown v-if="assocExpanded" class="h-4 w-4 text-surface-400" />
          <ChevronRight v-else class="h-4 w-4 text-surface-400" />
        </button>

        <div v-if="assocExpanded" class="mt-2 flex flex-wrap gap-1.5">
          <button
            v-for="refSub in tech.associations"
            :key="refSub.id"
            type="button"
            :class="[
              'inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium transition-transform hover:scale-[1.02]',
              getTagColorStyle(refSub.category_color).badgeClass,
            ]"
            @click="tech.navigateToSubtitle(refSub.id)"
          >
            <span :class="['h-1.5 w-1.5 rounded-full', getTagColorStyle(refSub.category_color).dotClass]" />
            <span>{{ refSub.title_name }} › {{ refSub.category_name }} › {{ refSub.name }}</span>
          </button>
        </div>
      </section>

      <!-- Loading / Empty / Snippets List -->
      <div
        v-if="tech.loading"
        class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-14 text-sm text-surface-500 dark:border-surface-800 dark:bg-surface-900"
      >
        <Loader2 class="h-4 w-4 animate-spin" />
        Cargando snippets técnicos...
      </div>

      <div
        v-else-if="tech.snippets.length === 0"
        class="rounded-xl border border-surface-200 bg-surface-0 px-6 py-12 text-center text-xs text-surface-500 dark:border-surface-800 dark:bg-surface-900 dark:text-surface-400"
      >
        <template v-if="tech.search.trim() || tech.onlyFavorites">
          No hay snippets que coincidan con el filtro actual.
        </template>
        <template v-else-if="tech.tree.length === 0">
          Crea un <strong>Espacio</strong> (y opcionalmente una <strong>Sección</strong> o <strong>Tema</strong>) en el árbol izquierdo, o importa tus datos v1 desde Configuración.
        </template>
        <template v-else>
          No hay snippets en este ámbito. Pulsa <strong>Nuevo Snippet</strong> para crear uno.
        </template>
      </div>

      <div v-else class="flex w-full flex-col gap-3">
        <TechSnippetCard
          v-for="snip in tech.snippets"
          :key="snip.id"
          :snippet="snip"
          :show-path-badge="!tech.selectedSubtitleId"
          :is-highlighted="tech.highlightedId === snip.id"
          :is-expanded="tech.expandedSnippetIds.has(snip.id)"
          @toggle-expand="tech.toggleSnippetExpanded"
          @toggle-favorite="tech.toggleFavorite"
          @toggle-block-collapse="tech.toggleBlockCollapsed"
          @edit="openEditSnippet"
          @trash="handleTrash"
          @preview-image="openPreview"
        />
      </div>

      <SmartPaginator
        v-if="tech.total > 0"
        :total="tech.total"
        :page="tech.page"
        :page-size="tech.pageSize"
        @update:page="(p) => tech.fetchSnippets(p)"
        @update:page-size="(s) => tech.setPageSize(s)"
      />
    </div>

    <TechSnippetDrawer v-model:visible="drawerOpen" :editing-snippet="editingSnippet" />
    <TechNodeFormDialog v-model:visible="nodeModalOpen" :target="nodeModalTarget" />
    <TechGalleryDialog v-model:visible="galleryOpen" @go-to-snippet="focusAndScrollToSnippet" />
    <TechTrashDialog v-model:visible="trashOpen" />
    <ImageLightbox
      v-model:visible="lightboxOpen"
      :src="lightboxSrc"
      :caption="lightboxCaption"
    />
  </div>
</template>
