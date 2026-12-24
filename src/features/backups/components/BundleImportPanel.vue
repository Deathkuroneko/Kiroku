<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import ProgressBar from "primevue/progressbar";
import { CheckCircle2, FileArchive, Upload } from "@lucide/vue";

import type {
  BundleImportReport,
  BundleImportStrategy,
  BundleManifest,
} from "@/types/backup";
import {
  bundleImport,
  bundleInspect,
  isTauriRuntime,
  onBackupProgress,
} from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useTechStore } from "@/stores/useTechStore";
import { useMediaStore } from "@/stores/useMediaStore";
import { useVaultStore } from "@/stores/useVaultStore";

const toast = useToast();
const core = useCoreStore();
const tech = useTechStore();
const media = useMediaStore();
const vault = useVaultStore();

const bundlePath = ref("");
const manifest = ref<BundleManifest | null>(null);
const strategy = ref<BundleImportStrategy>("skip");

const inspecting = ref(false);
const importing = ref(false);
const progressPercent = ref(0);
const progressStage = ref("");
const lastReport = ref<BundleImportReport | null>(null);

let unlistenProgress: UnlistenFn | null = null;

function formatDate(iso: string): string {
  try {
    return new Date(iso).toLocaleString();
  } catch {
    return iso;
  }
}

async function handlePickBundle() {
  if (!isTauriRuntime()) return;
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Seleccionar paquete .dsbundle",
    filters: [{ name: "Kiroku Bundle", extensions: ["dsbundle", "zip"] }],
  });
  if (typeof selected !== "string" || !selected) return;

  inspecting.value = true;
  lastReport.value = null;
  try {
    manifest.value = await bundleInspect(selected);
    bundlePath.value = selected;
  } catch (err) {
    manifest.value = null;
    bundlePath.value = "";
    toast.add({
      severity: "error",
      summary: "Paquete .dsbundle inválido",
      detail: err instanceof Error ? err.message : String(err),
      life: 4500,
    });
  } finally {
    inspecting.value = false;
  }
}

async function handleImport() {
  if (!isTauriRuntime() || !bundlePath.value) return;
  importing.value = true;
  progressPercent.value = 5;
  progressStage.value = "Iniciando importación...";
  try {
    const report = await bundleImport(bundlePath.value, strategy.value);
    lastReport.value = report;

    await Promise.all([
      core.loadCoreData(),
      tech.initTech(),
      media.initMedia(),
      vault.initVault(),
    ]);

    const totalImported =
      report.tech_imported + report.media_imported + report.vault_imported;
    toast.add({
      severity: "success",
      summary: "Importación completada",
      detail: `${totalImported} registro(s) importados y ${report.attachments_restored} imagen(es) AVIF restauradas.`,
      life: 4500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error importando paquete",
      detail: err instanceof Error ? err.message : String(err),
      life: 4500,
    });
  } finally {
    importing.value = false;
  }
}

onMounted(async () => {
  if (!isTauriRuntime()) return;
  unlistenProgress = await onBackupProgress((payload) => {
    if (importing.value) {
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
  <section
    class="flex flex-col gap-4 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
  >
    <div>
      <h2 class="text-sm font-semibold text-surface-900 dark:text-surface-100">
        Importar paquete portátil (.dsbundle)
      </h2>
      <p class="mt-1 text-xs text-surface-500 dark:text-surface-400">
        Inspecciona el contenido antes de importar y elige cómo resolver registros con el mismo identificador UUID v7.
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <Button
        size="small"
        severity="secondary"
        outlined
        label="Elegir archivo .dsbundle"
        :loading="inspecting"
        @click="handlePickBundle"
      >
        <template #icon>
          <FileArchive class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
      <span v-if="bundlePath" class="truncate font-mono text-[11px] text-surface-500">
        {{ bundlePath }}
      </span>
    </div>

    <!-- Manifest Preview -->
    <div
      v-if="manifest"
      class="flex flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-50/70 p-4 text-xs dark:border-surface-800 dark:bg-surface-950/60"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <span class="font-semibold text-surface-900 dark:text-surface-100">
          Vista previa del paquete ({{ manifest.app }} · v{{ manifest.format_version }})
        </span>
        <span class="rounded-full bg-primary-500/12 px-2 py-0.5 text-[10px] font-semibold uppercase text-primary-600 dark:text-primary-300">
          Alcance: {{ manifest.scope }}
        </span>
      </div>
      <p class="text-[11px] text-surface-500 dark:text-surface-400">
        Exportado el {{ formatDate(manifest.exported_at) }}
      </p>
      <div class="grid grid-cols-2 gap-2 sm:grid-cols-5">
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Tech snippets</p>
          <p class="text-sm font-bold">{{ manifest.counts.tech_snippets }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Fichas Media</p>
          <p class="text-sm font-bold">{{ manifest.counts.media_items }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Vault</p>
          <p class="text-sm font-bold">{{ manifest.counts.vault_items }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Tags</p>
          <p class="text-sm font-bold">{{ manifest.counts.tags }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Adjuntos</p>
          <p class="text-sm font-bold">{{ manifest.counts.attachments }}</p>
        </div>
      </div>

      <!-- Conflict Strategy -->
      <div class="flex flex-col gap-1.5 pt-1">
        <span class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Estrategia ante conflictos (mismo UUID)
        </span>
        <div class="inline-flex w-fit flex-wrap gap-1.5 rounded-xl border border-surface-200 bg-surface-100/80 p-1 dark:border-surface-800 dark:bg-surface-900">
          <button
            type="button"
            :class="[
              'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
              strategy === 'skip'
                ? 'bg-surface-0 text-primary-600 shadow-xs dark:bg-surface-800 dark:text-primary-300'
                : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
            ]"
            @click="strategy = 'skip'"
          >
            Omitir registros existentes
          </button>
          <button
            type="button"
            :class="[
              'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
              strategy === 'overwrite'
                ? 'bg-surface-0 text-amber-600 shadow-xs dark:bg-surface-800 dark:text-amber-300'
                : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
            ]"
            @click="strategy = 'overwrite'"
          >
            Sobrescribir existentes
          </button>
        </div>
      </div>

      <div class="pt-1">
        <Button size="small" label="Importar paquete" :loading="importing" @click="handleImport">
          <template #icon>
            <Upload class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>

    <div v-if="importing" class="space-y-1.5">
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
        Resumen de importación
      </div>
      <p class="text-[11px]">
        Tech: <strong>{{ lastReport.tech_imported }}</strong> imp. ({{ lastReport.tech_skipped }} om.) ·
        Media: <strong>{{ lastReport.media_imported }}</strong> imp. ({{ lastReport.media_skipped }} om.) ·
        Vault: <strong>{{ lastReport.vault_imported }}</strong> imp. ({{ lastReport.vault_skipped }} om.) ·
        Tags: <strong>{{ lastReport.tags_imported }}</strong> ·
        AVIF restaurados: <strong>{{ lastReport.attachments_restored }}</strong>
      </p>
    </div>
  </section>
</template>
