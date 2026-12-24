<script setup lang="ts">
import { open } from "@tauri-apps/plugin-dialog";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import InputNumber from "primevue/inputnumber";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import { FileSearch } from "@lucide/vue";

import type { VaultExecutionType, VaultStorageStatus } from "@/types/vault";
import { inspectFileMetadata, isTauriRuntime } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import {
  formatFileSize,
  VAULT_EXECUTION_OPTIONS,
  VAULT_STORAGE_OPTIONS,
} from "@/features/vault/constants/vaultOptions";

export interface VaultStorageModel {
  execution_type: VaultExecutionType;
  storage_status: VaultStorageStatus;
  storage_root_id: string | null;
  relative_folder: string;
  file_name: string;
  file_ext: string;
  file_size_bytes: number | null;
}

const model = defineModel<VaultStorageModel>({ required: true });

const core = useCoreStore();
const toast = useToast();

function normalizeForMatch(p: string): string {
  return p.trim().replace(/\\/g, "/").replace(/\/+$/, "");
}

async function detectFromLocalFile() {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "La inspección nativa de archivos solo funciona en escritorio.",
      life: 3000,
    });
    return;
  }

  try {
    const picked = await open({
      multiple: false,
      directory: false,
      title: "Seleccionar archivo para detectar metadatos (sin copiar)",
    });
    if (typeof picked !== "string" || !picked) return;

    const meta = await inspectFileMetadata(picked);
    model.value.file_name = meta.file_name;
    model.value.file_ext = meta.extension;
    model.value.file_size_bytes = meta.size_bytes;

    // Match against configured storage roots (longest prefix wins)
    const parentNorm = normalizeForMatch(meta.parent_dir);
    const parentLower = parentNorm.toLowerCase();

    let bestMatch: { rootId: string; locationType: string; relFolder: string; len: number } | null =
      null;

    for (const root of core.storageRoots) {
      for (const rawBase of [root.path_windows, root.path_linux]) {
        if (!rawBase?.trim()) continue;
        const baseNorm = normalizeForMatch(rawBase);
        const baseLower = baseNorm.toLowerCase();

        if (parentLower === baseLower) {
          if (!bestMatch || baseNorm.length > bestMatch.len) {
            bestMatch = {
              rootId: root.id,
              locationType: root.location_type,
              relFolder: "",
              len: baseNorm.length,
            };
          }
        } else if (parentLower.startsWith(`${baseLower}/`)) {
          const rel = parentNorm.slice(baseNorm.length + 1);
          if (!bestMatch || baseNorm.length > bestMatch.len) {
            bestMatch = {
              rootId: root.id,
              locationType: root.location_type,
              relFolder: rel,
              len: baseNorm.length,
            };
          }
        }
      }
    }

    if (bestMatch) {
      model.value.storage_root_id = bestMatch.rootId;
      model.value.relative_folder = bestMatch.relFolder;
      if (model.value.storage_status === "none") {
        model.value.storage_status = bestMatch.locationType === "server" ? "server" : "pc";
      }
      toast.add({
        severity: "success",
        summary: "Archivo y raíz detectados",
        detail: `${meta.file_name} (${formatFileSize(meta.size_bytes)})`,
        life: 3000,
      });
    } else {
      model.value.relative_folder = meta.parent_dir;
      if (model.value.storage_status === "none") {
        model.value.storage_status = "pc";
      }
      toast.add({
        severity: "info",
        summary: "Metadatos detectados",
        detail: `${meta.file_name} (${formatFileSize(meta.size_bytes)}). Se guardó la carpeta original para abrir en el explorador; puedes asignar una raíz cuando gustes.`,
        life: 4000,
      });
    }
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error inspeccionando archivo",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}
</script>

<template>
  <section
    class="flex flex-col gap-3 rounded-xl border border-surface-200 bg-surface-50/70 p-3.5 dark:border-surface-800 dark:bg-surface-950/60"
  >
    <div class="flex flex-wrap items-center justify-between gap-2">
      <span class="text-xs font-semibold text-surface-700 dark:text-surface-200">
        Archivo y almacenamiento (sin copiar el archivo)
      </span>
      <Button
        type="button"
        size="small"
        severity="secondary"
        outlined
        label="Detectar desde archivo local"
        @click="detectFromLocalFile"
      >
        <template #icon>
          <FileSearch class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Tipo de ejecución
        </label>
        <Select
          v-model="model.execution_type"
          :options="VAULT_EXECUTION_OPTIONS"
          option-label="label"
          option-value="value"
          size="small"
        />
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Estado de guardado
        </label>
        <Select
          v-model="model.storage_status"
          :options="VAULT_STORAGE_OPTIONS"
          option-label="label"
          option-value="value"
          size="small"
        />
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Raíz de almacenamiento
        </label>
        <Select
          v-model="model.storage_root_id"
          :options="core.storageRoots"
          option-label="name"
          option-value="id"
          show-clear
          size="small"
          placeholder="Seleccionar raíz..."
        />
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Subcarpeta relativa
        </label>
        <InputText
          v-model="model.relative_folder"
          size="small"
          placeholder="Ej. 2026/VisualNovels"
          class="font-mono !text-xs"
        />
      </div>
    </div>

    <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
      <div class="flex flex-col gap-1 sm:col-span-2">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Nombre exacto del archivo
        </label>
        <InputText
          v-model="model.file_name"
          size="small"
          placeholder="Ej. Juego_v1.4.2.rar"
          class="font-mono !text-xs"
        />
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Extensión
        </label>
        <InputText
          v-model="model.file_ext"
          size="small"
          placeholder=".rar"
          class="font-mono !text-xs"
        />
      </div>
    </div>

    <div class="flex items-center gap-3">
      <div class="flex w-48 flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Tamaño (bytes)
        </label>
        <InputNumber v-model="model.file_size_bytes" size="small" :min="0" :use-grouping="false" />
      </div>
      <span class="mt-4 text-xs text-surface-500 dark:text-surface-400">
        ≈ {{ formatFileSize(model.file_size_bytes) }}
      </span>
    </div>
  </section>
</template>
