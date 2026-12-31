<script setup lang="ts">
import { computed } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import {
  AlertTriangle,
  Copy,
  FolderOpen,
  HardDrive,
} from "@lucide/vue";

import type { VaultItemDto } from "@/types/vault";
import { isTauriRuntime, revealInFileManager } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import VaultFileExtBadge from "@/features/vault/components/VaultFileExtBadge.vue";
import { resolveVaultFileIcon } from "@/features/vault/utils/vaultFileIcon";
import {
  formatFileSize,
  getExecutionMeta,
  getStorageMeta,
  resolveVaultFullPath,
} from "@/features/vault/constants/vaultOptions";

const props = defineProps<{
  item: VaultItemDto;
  isMissingLocal: boolean;
}>();

const core = useCoreStore();
const toast = useToast();

const root = computed(() =>
  props.item.storage_root_id ? core.storageRootMap.get(props.item.storage_root_id) : undefined,
);

const resolvedPath = computed(() =>
  resolveVaultFullPath(root.value, props.item.relative_folder, props.item.file_name),
);

const storageMeta = computed(() => getStorageMeta(props.item.storage_status));
const execMeta = computed(() => getExecutionMeta(props.item.execution_type));
const fileIconMeta = computed(() =>
  resolveVaultFileIcon(
    props.item.file_ext,
    props.item.file_name,
    props.item.execution_type,
  ),
);

async function copyText(text: string | null | undefined, label: string) {
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    toast.add({
      severity: "success",
      summary: `${label} copiado`,
      detail: text,
      life: 2200,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo copiar",
      detail: err instanceof Error ? err.message : String(err),
      life: 3000,
    });
  }
}

async function handleReveal() {
  if (!resolvedPath.value) return;
  if (!isTauriRuntime()) return;
  try {
    await revealInFileManager(resolvedPath.value);
  } catch (err) {
    toast.add({
      severity: "warn",
      summary: "No se pudo abrir en el explorador",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}
</script>

<template>
  <div
    class="relative overflow-hidden rounded-xl border border-surface-200 bg-surface-50/80 p-3.5 text-xs dark:border-surface-800 dark:bg-surface-950/70"
  >
    <!-- Subtle File Category Watermark -->
    <component
      :is="fileIconMeta.icon"
      aria-hidden="true"
      :class="[
        'pointer-events-none absolute -right-2 -bottom-3 h-24 w-24 select-none opacity-[0.07] dark:opacity-[0.08]',
        fileIconMeta.iconClass,
      ]"
      :stroke-width="1.5"
    />

    <div class="relative z-10 flex flex-col gap-2.5">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex flex-wrap items-center gap-2">
          <span class="flex items-center gap-1.5 font-semibold text-surface-700 dark:text-surface-200">
            <HardDrive class="h-3.5 w-3.5 text-surface-400" />
            Archivo y ubicación
          </span>
          <span :class="['rounded-full border px-2 py-0.5 text-[11px] font-medium', storageMeta.badgeClass]">
            {{ storageMeta.label }}
          </span>
          <span :class="['rounded-full border px-2 py-0.5 text-[11px] font-medium', execMeta.badgeClass]">
            {{ execMeta.label }}
          </span>
          <VaultFileExtBadge
            :file-ext="item.file_ext"
            :file-name="item.file_name"
            :execution-type="item.execution_type"
            size="md"
          />
          <span class="text-surface-500 dark:text-surface-400">
            {{ formatFileSize(item.file_size_bytes) }}
          </span>
        </div>

        <span
          v-if="isMissingLocal"
          class="inline-flex items-center gap-1 rounded-full border border-amber-500/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-medium text-amber-700 dark:text-amber-300"
        >
          <AlertTriangle class="h-3 w-3" />
          Archivo local no encontrado
        </span>
      </div>

      <dl class="grid grid-cols-1 gap-1 text-[11px]">
        <div v-if="item.storage_root_name || root" class="flex gap-2">
          <dt class="w-18 shrink-0 text-surface-400">Raíz:</dt>
          <dd class="font-medium text-surface-700 dark:text-surface-200">
            {{ root?.name ?? item.storage_root_name }}
          </dd>
        </div>
        <div v-if="item.file_name" class="flex gap-2">
          <dt class="w-18 shrink-0 text-surface-400">Archivo:</dt>
          <dd class="break-all font-mono text-surface-800 dark:text-surface-100">
            {{ item.file_name }}
          </dd>
        </div>
        <div v-if="resolvedPath" class="flex gap-2">
          <dt class="w-18 shrink-0 text-surface-400">Ruta:</dt>
          <dd class="break-all font-mono text-surface-600 dark:text-surface-300">
            {{ resolvedPath }}
          </dd>
        </div>
      </dl>

      <div class="flex flex-wrap items-center gap-1.5 pt-0.5">
        <Button
          v-if="item.file_name"
          size="small"
          severity="secondary"
          outlined
          label="Copiar nombre"
          @click.stop="copyText(item.file_name, 'Nombre')"
        >
          <template #icon>
            <Copy class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button
          v-if="resolvedPath"
          size="small"
          severity="secondary"
          outlined
          label="Copiar ruta"
          @click.stop="copyText(resolvedPath, 'Ruta')"
        >
          <template #icon>
            <Copy class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button
          v-if="resolvedPath"
          size="small"
          severity="secondary"
          outlined
          label="Abrir en explorador"
          @click.stop="handleReveal"
        >
          <template #icon>
            <FolderOpen class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>
  </div>
</template>
