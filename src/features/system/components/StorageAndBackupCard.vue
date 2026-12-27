<script setup lang="ts">
import { computed, ref } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import {
  AlertTriangle,
  Archive,
  CheckCircle2,
  Database,
  HardDrive,
  Sparkles,
} from "@lucide/vue";

import type { BackupHealthDto, StorageBucketDto } from "@/types/system";
import { isTauriRuntime, sweepOrphanAttachments } from "@/api";
import { useUiStore } from "@/stores/useUiStore";
import {
  formatBytes,
  formatRelativeDateTime,
  isBackupFresh,
} from "@/shared/utils/formatters";

const props = defineProps<{
  dbBytes: number;
  totalAttachmentsBytes: number;
  totalAttachmentsFiles: number;
  storageBuckets: StorageBucketDto[];
  backupHealth: BackupHealthDto;
}>();

const emit = defineEmits<{
  refresh: [];
}>();

const ui = useUiStore();
const toast = useToast();
const sweeping = ref(false);

const totalDiskBytes = computed(
  () => props.dbBytes + props.totalAttachmentsBytes,
);

const nonEmptyBuckets = computed(() =>
  props.storageBuckets.filter((b) => b.bytes > 0),
);

const backupHealthy = computed(() =>
  isBackupFresh(props.backupHealth.last_backup_at, 7),
);

function bucketBarColor(key: string): string {
  if (key === "tech") return "bg-sky-500";
  if (key === "media") return "bg-violet-500";
  if (key === "notes") return "bg-cyan-500";
  return "bg-emerald-500";
}

function bucketPercent(bytes: number): number {
  if (props.totalAttachmentsBytes <= 0) return 0;
  return Math.max(2, Math.round((bytes / props.totalAttachmentsBytes) * 100));
}

async function handleSweepOrphans() {
  if (!isTauriRuntime()) return;
  sweeping.value = true;
  try {
    const report = await sweepOrphanAttachments();
    if (report.files_removed === 0 && report.db_rows_removed === 0) {
      toast.add({
        severity: "info",
        summary: "Almacenamiento limpio",
        detail: "No se encontraron imágenes huérfanas.",
        life: 3000,
      });
    } else {
      toast.add({
        severity: "success",
        summary: "Imágenes huérfanas limpiadas",
        detail: `${report.files_removed} archivo(s) eliminados (${formatBytes(report.bytes_freed)} liberados).`,
        life: 4000,
      });
      emit("refresh");
    }
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error limpiando huérfanas",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    sweeping.value = false;
  }
}
</script>

<template>
  <section
    class="flex flex-col gap-4 rounded-xl border border-surface-200 bg-surface-0 p-4 dark:border-surface-800 dark:bg-surface-900"
  >
    <!-- Storage Breakdown -->
    <div class="flex flex-col gap-3">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <HardDrive class="h-4 w-4 text-primary-500" />
          <h2 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
            Almacenamiento local
          </h2>
        </div>

        <Button
          size="small"
          severity="secondary"
          outlined
          label="Limpiar huérfanas"
          :loading="sweeping"
          @click="handleSweepOrphans"
        >
          <template #icon>
            <Sparkles class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>

      <div class="grid grid-cols-2 gap-2.5">
        <div
          class="rounded-lg border border-surface-200 bg-surface-50/70 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/50"
        >
          <span class="flex items-center gap-1.5 text-[11px] text-surface-500 dark:text-surface-400">
            <Database class="h-3 w-3" />
            Base SQLite (<code>kiroku.db</code>)
          </span>
          <p class="mt-0.5 text-sm font-bold text-surface-900 dark:text-surface-100">
            {{ formatBytes(dbBytes) }}
          </p>
        </div>

        <div
          class="rounded-lg border border-surface-200 bg-surface-50/70 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/50"
        >
          <span class="text-[11px] text-surface-500 dark:text-surface-400">
            Adjuntos AVIF ({{ totalAttachmentsFiles }} archivos)
          </span>
          <p class="mt-0.5 text-sm font-bold text-surface-900 dark:text-surface-100">
            {{ formatBytes(totalAttachmentsBytes) }}
          </p>
        </div>
      </div>

      <!-- Proportional Bar -->
      <div class="flex flex-col gap-2">
        <div
          v-if="totalAttachmentsBytes > 0"
          class="flex h-2 w-full overflow-hidden rounded-full bg-surface-200 dark:bg-surface-800"
        >
          <div
            v-for="b in nonEmptyBuckets"
            :key="b.key"
            :style="{ width: `${bucketPercent(b.bytes)}%` }"
            :class="['h-full transition-all', bucketBarColor(b.key)]"
            :title="`${b.label}: ${formatBytes(b.bytes)} (${b.files} archivos)`"
          />
        </div>

        <div class="flex flex-col gap-1.5">
          <div
            v-for="b in storageBuckets"
            :key="b.key"
            class="flex items-center justify-between text-xs"
          >
            <span class="flex items-center gap-2 text-surface-700 dark:text-surface-300">
              <span :class="['h-2.5 w-2.5 rounded-full', bucketBarColor(b.key)]" />
              <span class="font-medium">{{ b.label }}</span>
              <span class="text-[11px] text-surface-400">({{ b.files }} .avif)</span>
            </span>
            <span class="font-mono text-xs font-medium text-surface-700 dark:text-surface-200">
              {{ formatBytes(b.bytes) }}
            </span>
          </div>
        </div>

        <p class="text-right text-[11px] text-surface-400">
          Total visible: <strong class="text-surface-600 dark:text-surface-300">{{ formatBytes(totalDiskBytes) }}</strong>
        </p>
      </div>
    </div>

    <!-- Backup Health -->
    <div class="flex flex-col gap-2.5 border-t border-surface-200 pt-3.5 dark:border-surface-800">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <Archive class="h-4 w-4 text-primary-500" />
          <h3 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
            Respaldo incremental
          </h3>
        </div>

        <Button
          size="small"
          severity="secondary"
          outlined
          label="Ir a Respaldos"
          @click="ui.setActiveSection('backups')"
        >
          <template #icon>
            <Archive class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>

      <div
        class="flex flex-col gap-1.5 rounded-lg border border-surface-200 bg-surface-50/70 p-3 text-xs dark:border-surface-800 dark:bg-surface-950/50"
      >
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="flex items-center gap-1.5 font-medium text-surface-800 dark:text-surface-100">
            <CheckCircle2 v-if="backupHealthy" class="h-3.5 w-3.5 text-emerald-500" />
            <AlertTriangle v-else class="h-3.5 w-3.5 text-amber-500" />
            <template v-if="backupHealth.last_backup_at">
              Último respaldo: {{ formatRelativeDateTime(backupHealth.last_backup_at) }}
            </template>
            <template v-else>Sin respaldo ejecutado aún</template>
          </span>

          <span
            v-if="backupHealth.target_dir"
            :class="[
              'rounded-full px-2 py-0.5 text-[10px] font-semibold',
              backupHealth.target_accessible
                ? 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300'
                : 'bg-amber-500/15 text-amber-700 dark:text-amber-300',
            ]"
          >
            {{ backupHealth.target_accessible ? "Ruta accesible" : "Ruta no conectada" }}
          </span>
        </div>

        <p
          v-if="backupHealth.target_dir"
          class="truncate font-mono text-[11px] text-surface-500 dark:text-surface-400"
          :title="backupHealth.target_dir"
        >
          {{ backupHealth.target_dir }}
        </p>
        <p v-else class="text-[11px] text-surface-500 dark:text-surface-400">
          Configura una carpeta local, OneDrive/Drive o NAS para respaldos incrementales.
        </p>

        <p v-if="backupHealth.target_dir" class="text-[11px] text-surface-500 dark:text-surface-400">
          Snapshots:
          <strong>{{ backupHealth.snapshot_count ?? "—" }}</strong> / retención máxima
          <strong>{{ backupHealth.retention_count }}</strong>
        </p>
      </div>
    </div>
  </section>
</template>
