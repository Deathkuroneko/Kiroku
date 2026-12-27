<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import { Link2, Loader2, Plus } from "@lucide/vue";

import type { LinkDuplicateMatchDto, LinkFolderDto, LinkItemDto } from "@/types/links";
import { useLinksStore } from "@/stores/useLinksStore";
import { useSearchStore } from "@/stores/useSearchStore";
import SmartPaginator from "@/shared/components/SmartPaginator.vue";
import LinksFolderPanel from "@/features/links/components/LinksFolderPanel.vue";
import LinkFolderFormDialog from "@/features/links/components/LinkFolderFormDialog.vue";
import LinksToolbar from "@/features/links/components/LinksToolbar.vue";
import LinkRowCard from "@/features/links/components/LinkRowCard.vue";
import LinkFormDrawer from "@/features/links/components/LinkFormDrawer.vue";
import LinksTrashDialog from "@/features/links/components/LinksTrashDialog.vue";

const links = useLinksStore();
const searchStore = useSearchStore();
const toast = useToast();

const formOpen = ref(false);
const editingItem = ref<LinkItemDto | null>(null);

const folderDialogOpen = ref(false);
const editingFolder = ref<LinkFolderDto | null>(null);

const trashOpen = ref(false);

const activeHeading = computed(() => {
  if (links.uncategorizedOnly) return "Sin carpeta";
  if (links.selectedFolderId) {
    const found = links.folders.find((f) => f.id === links.selectedFolderId);
    return found ? found.name : "Recursos";
  }
  return "Todos los recursos";
});

function openCreateLink() {
  editingItem.value = null;
  formOpen.value = true;
}

function openEditLink(item: LinkItemDto) {
  editingItem.value = item;
  formOpen.value = true;
}

function openCreateFolder() {
  editingFolder.value = null;
  folderDialogOpen.value = true;
}

function openEditFolder(folder: LinkFolderDto) {
  editingFolder.value = folder;
  folderDialogOpen.value = true;
}

async function handleToggleFavorite(item: LinkItemDto) {
  try {
    await links.toggleFavorite(item.id);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error actualizando favorito",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  }
}

async function handleSoftDelete(item: LinkItemDto) {
  try {
    await links.softDeleteLink(item.id);
    toast.add({
      severity: "info",
      summary: "Enviado a papelera",
      detail: item.title,
      life: 2500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error eliminando recurso",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

async function handleViewExisting(match: LinkDuplicateMatchDto) {
  formOpen.value = false;
  if (match.is_in_trash) {
    await links.loadTrash();
    trashOpen.value = true;
    return;
  }
  await links.focusItemById(match.id);
}

async function consumeSelectedSearchEntity() {
  const sel = searchStore.selectedEntity;
  if (sel && sel.module === "links") {
    searchStore.selectedEntity = null;
    await links.focusItemById(sel.entityId);
  }
}

watch(
  () => searchStore.selectedEntity,
  () => {
    void consumeSelectedSearchEntity();
  },
);

onMounted(async () => {
  await links.initLinks();
  await consumeSelectedSearchEntity();
});
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <!-- Header -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <div
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500/12 text-emerald-600 dark:bg-emerald-400/15 dark:text-emerald-300"
        >
          <Link2 class="h-5 w-5" />
        </div>
        <div>
          <h1 class="text-lg font-semibold tracking-tight">
            Recursos · <span class="text-primary-600 dark:text-primary-300">{{ activeHeading }}</span>
          </h1>
          <p class="text-xs text-surface-500 dark:text-surface-400">
            Directorio local de enlaces, herramientas, repositorios y referencias con detección de duplicados.
          </p>
        </div>
      </div>
    </div>

    <!-- 2-Column Workspace -->
    <div class="flex flex-col items-start gap-4 lg:flex-row">
      <LinksFolderPanel
        @create-folder="openCreateFolder"
        @edit-folder="openEditFolder"
      />

      <div class="flex min-w-0 flex-1 flex-col gap-3">
        <LinksToolbar
          @create-link="openCreateLink"
          @open-trash="trashOpen = true"
        />

        <!-- Loading State -->
        <div
          v-if="links.loading && links.items.length === 0"
          class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-14 text-xs text-surface-500 dark:border-surface-800 dark:bg-surface-900"
        >
          <Loader2 class="h-4 w-4 animate-spin" />
          Cargando recursos...
        </div>

        <!-- Empty State -->
        <div
          v-else-if="links.items.length === 0"
          class="flex flex-col items-center justify-center gap-2.5 rounded-xl border border-dashed border-surface-300 bg-surface-0 px-6 py-12 text-center dark:border-surface-700 dark:bg-surface-900"
        >
          <Link2 class="h-8 w-8 text-surface-300 dark:text-surface-600" />
          <p class="text-sm font-medium text-surface-700 dark:text-surface-200">
            {{
              links.hasActiveFilters
                ? "Ningún recurso coincide con los filtros actuales"
                : "Todavía no hay recursos aquí"
            }}
          </p>
          <p class="max-w-md text-xs text-surface-500 dark:text-surface-400">
            {{
              links.hasActiveFilters
                ? "Prueba limpiando la búsqueda o cambiando el tipo y tag seleccionados."
                : "Guarda páginas útiles, repositorios, documentación o modelos IA para encontrarlos al instante con Ctrl+K."
            }}
          </p>
          <div class="pt-1">
            <Button
              v-if="links.hasActiveFilters"
              size="small"
              severity="secondary"
              outlined
              label="Limpiar filtros"
              @click="links.resetFilters()"
            />
            <Button
              v-else
              size="small"
              label="Agregar primer recurso"
              @click="openCreateLink"
            >
              <template #icon>
                <Plus class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
          </div>
        </div>

        <!-- Dense List -->
        <div v-else class="flex flex-col gap-2">
          <LinkRowCard
            v-for="item in links.items"
            :key="item.id"
            :item="item"
            :highlighted="links.highlightedId === item.id"
            @toggle-favorite="handleToggleFavorite"
            @edit="openEditLink"
            @delete="handleSoftDelete"
          />
        </div>

        <!-- Pagination -->
        <SmartPaginator
          v-if="links.total > 0"
          :total="links.total"
          :page="links.page"
          :page-size="links.pageSize"
          :page-size-options="[12, 24, 50]"
          @update:page="(p: number) => links.loadLinks(p)"
          @update:page-size="(s: number) => links.setPageSize(s)"
        />
      </div>
    </div>

    <!-- Drawers & Dialogs -->
    <LinkFormDrawer
      v-model:visible="formOpen"
      :editing-item="editingItem"
      @view-existing="handleViewExisting"
    />

    <LinkFolderFormDialog
      v-model:visible="folderDialogOpen"
      :editing-folder="editingFolder"
    />

    <LinksTrashDialog v-model:visible="trashOpen" />
  </div>
</template>
