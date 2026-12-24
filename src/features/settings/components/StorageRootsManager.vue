<script setup lang="ts">
import { ref } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import { HardDrive, Laptop, Pencil, Plus, Server, Trash2 } from "@lucide/vue";

import type { StorageLocationType, StorageRoot } from "@/types/core";
import { useCoreStore } from "@/stores/useCoreStore";
import StorageRootFormDialog from "@/features/settings/components/StorageRootFormDialog.vue";

const core = useCoreStore();
const confirm = useConfirm();
const toast = useToast();

const dialogVisible = ref(false);
const editingRoot = ref<StorageRoot | null>(null);

function locationMeta(type: StorageLocationType) {
  switch (type) {
    case "pc":
      return {
        label: "PC",
        icon: Laptop,
        badgeClass:
          "border-sky-500/30 bg-sky-500/12 text-sky-700 dark:border-sky-400/30 dark:bg-sky-400/15 dark:text-sky-300",
      };
    case "server":
      return {
        label: "Servidor",
        icon: Server,
        badgeClass:
          "border-purple-500/30 bg-purple-500/12 text-purple-700 dark:border-purple-400/30 dark:bg-purple-400/15 dark:text-purple-300",
      };
    case "external":
      return {
        label: "Externo",
        icon: HardDrive,
        badgeClass:
          "border-amber-500/35 bg-amber-500/15 text-amber-800 dark:border-amber-400/30 dark:bg-amber-400/15 dark:text-amber-300",
      };
  }
}

function openCreate() {
  editingRoot.value = null;
  dialogVisible.value = true;
}

function openEdit(root: StorageRoot) {
  editingRoot.value = root;
  dialogVisible.value = true;
}

function confirmDelete(root: StorageRoot) {
  confirm.require({
    header: "Eliminar raíz de almacenamiento",
    message: `¿Seguro que deseas eliminar "${root.name}"? Los ítems asociados quedarán sin raíz vinculada.`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        await core.deleteStorageRoot(root.id);
        toast.add({
          severity: "success",
          summary: "Raíz eliminada",
          detail: root.name,
          life: 2500,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando raíz",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    },
  });
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <p class="text-xs text-surface-500 dark:text-surface-400">
        Define rutas equivalentes en Windows y Linux para localizar archivos en PC, servidor o discos externos.
      </p>
      <Button size="small" label="Nueva raíz" @click="openCreate">
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <div
      v-if="core.storageRoots.length === 0"
      class="rounded-xl border border-surface-200 bg-surface-0 px-6 py-10 text-center text-xs text-surface-500 dark:border-surface-800 dark:bg-surface-900 dark:text-surface-400"
    >
      Aún no has configurado raíces de almacenamiento. Crea una para vincular tus archivos en Vault.
    </div>

    <div v-else class="grid grid-cols-1 gap-3 lg:grid-cols-2">
      <article
        v-for="root in core.storageRoots"
        :key="root.id"
        class="flex flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-0 p-4 dark:border-surface-800 dark:bg-surface-900"
      >
        <div class="flex items-start justify-between gap-2">
          <div class="flex items-center gap-2.5">
            <span
              :class="[
                'inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] font-medium',
                locationMeta(root.location_type).badgeClass,
              ]"
            >
              <component :is="locationMeta(root.location_type).icon" class="h-3 w-3" />
              {{ locationMeta(root.location_type).label }}
            </span>
            <h3 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
              {{ root.name }}
            </h3>
          </div>

          <div class="flex items-center gap-1">
            <Button text rounded size="small" severity="secondary" @click="openEdit(root)">
              <template #icon>
                <Pencil class="h-3.5 w-3.5" />
              </template>
            </Button>
            <Button text rounded size="small" severity="danger" @click="confirmDelete(root)">
              <template #icon>
                <Trash2 class="h-3.5 w-3.5" />
              </template>
            </Button>
          </div>
        </div>

        <dl class="space-y-1 text-xs">
          <div class="flex gap-2">
            <dt class="w-16 shrink-0 text-surface-400">Windows:</dt>
            <dd class="truncate font-mono text-surface-700 dark:text-surface-200">
              {{ root.path_windows || "—" }}
            </dd>
          </div>
          <div class="flex gap-2">
            <dt class="w-16 shrink-0 text-surface-400">Linux:</dt>
            <dd class="truncate font-mono text-surface-700 dark:text-surface-200">
              {{ root.path_linux || "—" }}
            </dd>
          </div>
        </dl>

        <p v-if="root.notes" class="text-xs text-surface-500 dark:text-surface-400">
          {{ root.notes }}
        </p>
      </article>
    </div>

    <StorageRootFormDialog v-model:visible="dialogVisible" :editing-root="editingRoot" />
  </div>
</template>
