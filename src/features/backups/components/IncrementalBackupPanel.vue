<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputNumber from "primevue/inputnumber";
import InputText from "primevue/inputtext";
import ProgressBar from "primevue/progressbar";
import Select from "primevue/select";
import {
  CheckCircle2,
  FolderOpen,
  HardDriveDownload,
  History,
  Play,
  RotateCcw,
  Save,
} from "@lucide/vue";

import type {
  AutoBackupFrequency,
  BackupConfig,
  IncrementalBackupReport,
  RestoreStageReport,
} from "@/types/backup";
import {
  appRestart,
  backupGetConfig,
  backupRunIncremental,
  backupSaveConfig,
  backupStageRestore,
  isTauriRuntime,
  onBackupProgress,
} from "@/api";
import { useUiStore } from "@/stores/useUiStore";

const ui = useUiStore();
const toast = useToast();
const confirm = useConfirm();

const config = ref<BackupConfig>({
  target_dir: "",
  retention_count: 10,
  last_backup_at: null,
  last_snapshot_path: null,
  auto_backup_frequency: "off",
});

const autoBackupFrequencyOptions: { value: AutoBackupFrequency; label: string }[] = [
  { value: "off", label: "Desactivado" },
  { value: "daily", label: "Diario (cada 24 h)" },
  { value: "weekly", label: "Semanal (cada 7 días)" },
  { value: "monthly", label: "Mensual (cada 30 días)" },
];

const savingCfg = ref(false);
const running = ref(false);
const progressPercent = ref(0);
const progressStage = ref("");
const lastReport = ref<IncrementalBackupReport | null>(null);

const stagingRestore = ref(false);
const restartDialogOpen = ref(false);
const restoreReport = ref<RestoreStageReport | null>(null);

let unlistenProgress: UnlistenFn | null = null;

function formatMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function formatDate(iso?: string | null): string {
  if (!iso) return "Nunca";
  try {
    return new Date(iso).toLocaleString();
  } catch {
    return iso;
  }
}

async function pickTargetDir() {
  if (!isTauriRuntime()) return;
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Seleccionar carpeta destino de respaldos",
  });
  if (typeof selected === "string" && selected) {
    config.value.target_dir = selected;
  }
}

async function handleSaveConfig() {
  if (!isTauriRuntime()) return;
  savingCfg.value = true;
  try {
    config.value = await backupSaveConfig(config.value);
    void ui.refreshBackupHealth();
    toast.add({
      severity: "success",
      summary: "Configuración guardada",
      detail: config.value.target_dir || "Retención actualizada.",
      life: 2600,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando configuración",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    savingCfg.value = false;
  }
}

async function handleRunBackup() {
  if (!isTauriRuntime()) return;
  if (!config.value.target_dir.trim()) {
    toast.add({
      severity: "warn",
      summary: "Carpeta requerida",
      detail: "Elige primero la carpeta destino para el respaldo incremental.",
      life: 3200,
    });
    return;
  }
  running.value = true;
  progressPercent.value = 5;
  progressStage.value = "Iniciando respaldo...";
  try {
    const report = await backupRunIncremental(
      config.value.target_dir,
      config.value.retention_count,
    );
    lastReport.value = report;
    config.value.last_backup_at = report.completed_at;
    config.value.last_snapshot_path = report.snapshot_path;
    void ui.refreshBackupHealth();
    toast.add({
      severity: "success",
      summary: "Respaldo incremental completado",
      detail: `${report.attachments_copied} AVIF nuevos, ${report.attachments_skipped} ya sincronizados.`,
      life: 4000,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error ejecutando respaldo",
      detail: err instanceof Error ? err.message : String(err),
      life: 4500,
    });
  } finally {
    running.value = false;
  }
}

async function handlePickSnapshotRestore() {
  if (!isTauriRuntime()) return;
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Seleccionar snapshot SQLite (.db) a restaurar",
    filters: [{ name: "SQLite Snapshot", extensions: ["db"] }],
  });
  if (typeof selected !== "string" || !selected) return;

  confirm.require({
    header: "Restaurar desde snapshot",
    message:
      "Se preparará este archivo .db para reemplazar la base de datos actual al reiniciar Kiroku (se guardará un respaldo .pre_restore.bak de seguridad). ¿Continuar?",
    acceptLabel: "Preparar restauración",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-warning p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      stagingRestore.value = true;
      try {
        restoreReport.value = await backupStageRestore(selected, null);
        restartDialogOpen.value = true;
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Snapshot inválido o error de restauración",
          detail: err instanceof Error ? err.message : String(err),
          life: 4500,
        });
      } finally {
        stagingRestore.value = false;
      }
    },
  });
}

async function handleRestartNow() {
  await appRestart();
}

onMounted(async () => {
  if (!isTauriRuntime()) return;
  config.value = await backupGetConfig();
  unlistenProgress = await onBackupProgress((payload) => {
    if (running.value) {
      progressPercent.value = payload.percent;
      progressStage.value = payload.stage;
    }
  });
});

onUnmounted(() => {
  unlistenProgress?.();
});
</script>

<template>
  <div class="flex flex-col gap-4">
    <!-- Incremental Backup Card -->
    <section
      class="flex flex-col gap-4 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
    >
      <div>
        <h2 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
          Respaldo Incremental (Carpeta local / Nube / Servidor)
        </h2>
        <p class="mt-1 text-xs leading-relaxed text-surface-500 dark:text-surface-400">
          Compatible con cualquier carpeta local, carpeta sincronizada de <strong>OneDrive / Google Drive Desktop</strong> o unidad montada de tu servidor. Genera un snapshot SQLite íntegro en caliente (<code>VACUUM INTO</code>) y copia solo los archivos <code>.avif</code> nuevos.
        </p>
      </div>

      <div class="grid grid-cols-1 gap-3 md:grid-cols-[minmax(0,1fr)_auto]">
        <div class="flex min-w-0 flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Carpeta destino del respaldo
          </label>
          <div class="flex min-w-0 gap-2">
            <InputText
              v-model="config.target_dir"
              size="small"
              placeholder="Ej. C:\Users\...\OneDrive\Backups\Kiroku"
              class="min-w-0 flex-1 font-mono !text-xs"
            />
            <Button
              size="small"
              severity="secondary"
              outlined
              label="Elegir"
              @click="pickTargetDir"
            >
              <template #icon>
                <FolderOpen class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
          </div>
        </div>

        <div class="grid grid-cols-1 gap-3 sm:grid-cols-[11rem_13.5rem]">
          <div class="flex w-full min-w-0 flex-col gap-1">
            <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
              Retener snapshots
            </label>
            <InputNumber
              v-model="config.retention_count"
              size="small"
              :min="1"
              :max="365"
              show-buttons
              fluid
              input-class="w-full min-w-0"
            />
          </div>

          <div class="flex w-full min-w-0 flex-col gap-1">
            <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
              Respaldo automático al iniciar
            </label>
            <Select
              v-model="config.auto_backup_frequency"
              :options="autoBackupFrequencyOptions"
              option-label="label"
              option-value="value"
              size="small"
              class="w-full"
            />
          </div>
        </div>
      </div>

      <p class="text-[11px] leading-relaxed text-surface-500 dark:text-surface-400">
        Se comprueba automáticamente al abrir Kiroku. Si la carpeta destino no está conectada, se omite sin mostrar errores.
      </p>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          size="small"
          severity="secondary"
          outlined
          label="Guardar configuración"
          :loading="savingCfg"
          @click="handleSaveConfig"
        >
          <template #icon>
            <Save class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button
          size="small"
          label="Ejecutar respaldo ahora"
          :loading="running"
          @click="handleRunBackup"
        >
          <template #icon>
            <Play class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>

      <div v-if="running" class="space-y-1.5">
        <div class="flex items-center justify-between text-xs">
          <span class="text-surface-600 dark:text-surface-300">{{ progressStage }}</span>
          <span class="font-mono text-surface-500">{{ progressPercent }}%</span>
        </div>
        <ProgressBar :value="progressPercent" :show-value="false" class="!h-1.5" />
      </div>

      <div
        v-if="lastReport"
        class="flex flex-col gap-1 rounded-xl border border-emerald-500/30 bg-emerald-500/8 p-3 text-xs text-emerald-800 dark:text-emerald-200"
      >
        <div class="flex items-center gap-1.5 font-semibold">
          <CheckCircle2 class="h-4 w-4 shrink-0" />
          Respaldo completado ({{ formatMb(lastReport.snapshot_size_bytes) }})
        </div>
        <p class="truncate font-mono text-[11px] opacity-85">{{ lastReport.snapshot_path }}</p>
        <p class="text-[11px]">
          AVIF nuevos: <strong>{{ lastReport.attachments_copied }}</strong> · Omitidos (ya existentes):
          <strong>{{ lastReport.attachments_skipped }}</strong> · Snapshots antiguos rotados:
          <strong>{{ lastReport.old_snapshots_pruned }}</strong>
        </p>
      </div>

      <div
        v-else-if="config.last_backup_at"
        class="flex items-center gap-2 rounded-lg border border-surface-200 bg-surface-50 px-3 py-2 text-xs text-surface-600 dark:border-surface-800 dark:bg-surface-950/60 dark:text-surface-300"
      >
        <History class="h-3.5 w-3.5 shrink-0 text-surface-400" />
        <span class="truncate">
          Último respaldo: <strong>{{ formatDate(config.last_backup_at) }}</strong>
          <span v-if="config.last_snapshot_path" class="ml-1 font-mono text-[11px] text-surface-400">
            ({{ config.last_snapshot_path }})
          </span>
        </span>
      </div>
    </section>

    <!-- Restore Snapshot Card -->
    <section
      class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
    >
      <div class="min-w-0 flex-1">
        <h3 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
          Restaurar desde snapshot (.db)
        </h3>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          Selecciona cualquier archivo de <code>snapshots/</code>; Kiroku detectará automáticamente la carpeta hermana <code>../attachments</code>, restaurará las imágenes faltantes y aplicará la base al reiniciar sin bloqueos.
        </p>
      </div>

      <Button
        size="small"
        severity="warn"
        outlined
        label="Seleccionar snapshot (.db)"
        :loading="stagingRestore"
        @click="handlePickSnapshotRestore"
      >
        <template #icon>
          <HardDriveDownload class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </section>

    <Dialog
      v-model:visible="restartDialogOpen"
      modal
      header="Restauración lista para aplicar"
      class="w-full max-w-md"
    >
      <div class="flex flex-col gap-3 text-xs text-surface-700 dark:text-surface-200">
        <p>
          El snapshot SQLite fue validado y preparado como <code>kiroku.db.pending_restore</code>.
          <span v-if="restoreReport && restoreReport.attachments_restored > 0">
            Además se restauraron <strong>{{ restoreReport.attachments_restored }}</strong> archivo(s) AVIF faltantes.
          </span>
        </p>
        <p class="text-surface-500 dark:text-surface-400">
          Reinicia Kiroku ahora para activar la base restaurada de forma segura.
        </p>
        <div class="flex justify-end gap-2 pt-2">
          <Button
            type="button"
            size="small"
            severity="secondary"
            text
            label="Más tarde"
            @click="restartDialogOpen = false"
          />
          <Button
            type="button"
            size="small"
            label="Reiniciar Kiroku ahora"
            @click="handleRestartNow"
          >
            <template #icon>
              <RotateCcw class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>
    </Dialog>
  </div>
</template>
