<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import { Loader2, ShieldCheck } from "@lucide/vue";

import type { VaultItemDto } from "@/types/vault";
import { useSearchStore } from "@/stores/useSearchStore";
import { useVaultStore } from "@/stores/useVaultStore";
import ImageLightbox from "@/shared/components/ImageLightbox.vue";
import SmartPaginator from "@/shared/components/SmartPaginator.vue";
import VaultToolbar from "@/features/vault/components/VaultToolbar.vue";
import VaultRowCard from "@/features/vault/components/VaultRowCard.vue";
import VaultGalleryCard from "@/features/vault/components/VaultGalleryCard.vue";
import VaultDetailDialog from "@/features/vault/components/VaultDetailDialog.vue";
import VaultFormDrawer from "@/features/vault/components/VaultFormDrawer.vue";
import VaultTrashDialog from "@/features/vault/components/VaultTrashDialog.vue";

const vault = useVaultStore();
const searchStore = useSearchStore();
const toast = useToast();

const drawerOpen = ref(false);
const editingItem = ref<VaultItemDto | null>(null);
const detailOpen = ref(false);
const detailItem = ref<VaultItemDto | null>(null);
const trashOpen = ref(false);
const lightboxOpen = ref(false);
const lightboxSrc = ref<string | null>(null);
const lightboxCaption = ref("");

function openCreate() {
  editingItem.value = null;
  drawerOpen.value = true;
}

function openEdit(item: VaultItemDto) {
  editingItem.value = item;
  drawerOpen.value = true;
}

function openDetail(item: VaultItemDto) {
  detailItem.value = item;
  detailOpen.value = true;
}

async function handleTrash(item: VaultItemDto) {
  try {
    await vault.moveToTrash(item.id);
    if (detailItem.value?.id === item.id) {
      detailOpen.value = false;
      detailItem.value = null;
    }
    toast.add({
      severity: "info",
      summary: "Movido a la papelera",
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

async function handleVerifyFiles() {
  try {
    const report = await vault.verifyLocalFiles();
    if (report.missing_ids.length === 0) {
      toast.add({
        severity: "success",
        summary: "Archivos locales verificados",
        detail: `${report.checked_count} archivo(s) en PC verificados correctamente.`,
        life: 3500,
      });
    } else {
      toast.add({
        severity: "warn",
        summary: "Archivos locales faltantes",
        detail: `${report.missing_ids.length} de ${report.checked_count} archivo(s) marcados en PC no se encontraron en disco.`,
        life: 4500,
      });
    }
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error verificando archivos",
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
  if (selected && selected.module === "vault") {
    searchStore.selectedEntity = null;
    await vault.focusItemById(selected.entityId);
    if (vault.viewMode === "gallery") {
      const target = vault.items.find((i) => i.id === selected.entityId);
      if (target) openDetail(target);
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
  await vault.initVault();
  await consumeSelectedEntity();
});
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <div class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <div
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-amber-500/15 text-amber-600 dark:text-amber-300"
        >
          <ShieldCheck class="h-5 w-5" />
        </div>
        <div>
          <h1 class="text-lg font-semibold tracking-tight">Vault</h1>
          <p class="text-xs text-surface-500 dark:text-surface-400">
            Archivo privado · {{ vault.total }} registro(s) activo(s)
          </p>
        </div>
      </div>
    </div>

    <VaultToolbar
      @create="openCreate"
      @open-trash="trashOpen = true"
      @verify-files="handleVerifyFiles"
    />

    <div
      v-if="vault.loading"
      class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-14 text-sm text-surface-500 dark:border-surface-800 dark:bg-surface-900"
    >
      <Loader2 class="h-4 w-4 animate-spin" />
      Cargando registros de Vault...
    </div>

    <div
      v-else-if="vault.items.length === 0"
      class="rounded-xl border border-surface-200 bg-surface-0 px-6 py-12 text-center text-xs text-surface-500 dark:border-surface-800 dark:bg-surface-900 dark:text-surface-400"
    >
      <template v-if="vault.hasActiveFilters">
        No hay registros en Vault que coincidan con los filtros seleccionados.
      </template>
      <template v-else>
        Aún no tienes registros en Vault. Pulsa <strong>Nuevo registro</strong> para agregar el primero.
      </template>
    </div>

    <!-- List View -->
    <div v-else-if="vault.viewMode === 'list'" class="flex w-full flex-col gap-2">
      <VaultRowCard
        v-for="(item, idx) in vault.items"
        :key="item.id"
        :item="item"
        :row-number="(vault.page - 1) * vault.pageSize + idx + 1"
        :is-expanded="vault.expandedIds.has(item.id)"
        :is-highlighted="vault.highlightedId === item.id"
        :is-missing-local="vault.missingFileIds.has(item.id)"
        @toggle="vault.toggleExpand"
        @edit="openEdit"
        @trash="handleTrash"
        @preview-cover="openPreview"
        @tag-click="vault.toggleTagFilter"
      />
    </div>

    <!-- Gallery View -->
    <div
      v-else
      class="grid w-full grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4"
    >
      <VaultGalleryCard
        v-for="item in vault.items"
        :key="item.id"
        :item="item"
        :is-highlighted="vault.highlightedId === item.id"
        :is-missing-local="vault.missingFileIds.has(item.id)"
        @select="openDetail"
      />
    </div>

    <SmartPaginator
      v-if="vault.total > 0"
      :total="vault.total"
      :page="vault.page"
      :page-size="vault.pageSize"
      @update:page="(p) => vault.fetchItems(p)"
      @update:page-size="(s) => vault.setPageSize(s)"
    />

    <VaultDetailDialog
      v-model:visible="detailOpen"
      :item="detailItem"
      :is-missing-local="detailItem ? vault.missingFileIds.has(detailItem.id) : false"
      @edit="openEdit"
      @trash="handleTrash"
      @preview-cover="openPreview"
      @tag-click="vault.toggleTagFilter"
    />
    <VaultFormDrawer v-model:visible="drawerOpen" :editing-item="editingItem" />
    <VaultTrashDialog v-model:visible="trashOpen" />
    <ImageLightbox
      v-model:visible="lightboxOpen"
      :src="lightboxSrc"
      :caption="lightboxCaption"
    />
  </div>
</template>
