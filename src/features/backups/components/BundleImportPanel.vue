<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import ProgressBar from "primevue/progressbar";
import { CheckCircle2, FileArchive, Info, Upload } from "@lucide/vue";

import type {
  BundleDiscardRef,
  BundleImportPreview,
  BundleImportReport,
  BundleImportStrategy,
} from "@/types/backup";
import {
  bundleImport,
  isTauriRuntime,
  onBackupProgress,
  previewDsbundleImport,
} from "@/api";
import { useUiStore } from "@/stores/useUiStore";
import { useCoreStore } from "@/stores/useCoreStore";
import { useTechStore } from "@/stores/useTechStore";
import { useMediaStore } from "@/stores/useMediaStore";
import { useLinksStore } from "@/stores/useLinksStore";
import { useNotesStore } from "@/stores/useNotesStore";
import { useVaultStore } from "@/stores/useVaultStore";
import BundleIncomingDeletedPanel from "@/features/backups/components/BundleIncomingDeletedPanel.vue";
import BundleReconciliationPanel from "@/features/backups/components/BundleReconciliationPanel.vue";

const ui = useUiStore();
const toast = useToast();
const core = useCoreStore();
const tech = useTechStore();
const media = useMediaStore();
const links = useLinksStore();
const notes = useNotesStore();
const vault = useVaultStore();

const bundlePath = ref("");
const preview = ref<BundleImportPreview | null>(null);
const strategy = ref<BundleImportStrategy>("skip");
const discardItems = ref<BundleDiscardRef[]>([]);
const skipIncomingItems = ref<BundleDiscardRef[]>([]);

const inspecting = ref(false);
const importing = ref(false);
const progressPercent = ref(0);
const progressStage = ref("");
const lastReport = ref<BundleImportReport | null>(null);

let unlistenProgress: UnlistenFn | null = null;

const manifest = computed(() => preview.value?.manifest ?? null);

const hasReconciliationAlerts = computed(() => {
  if (!preview.value) return false;
  const hasMissing =
    preview.value.reconciliation_supported && preview.value.missing_local_items.length > 0;
  const hasIncomingDeleted = preview.value.incoming_locally_deleted.length > 0;
  return hasMissing || hasIncomingDeleted;
});

function formatDate(iso: string): string {
  try {
    return new Date(iso).toLocaleString();
  } catch {
    return iso;
  }
}

async function runPreview(path: string) {
  if (!isTauriRuntime() || !path) return;
  inspecting.value = true;
  try {
    const result = await previewDsbundleImport(path, ui.vaultVisible);
    preview.value = result;
    bundlePath.value = path;
    discardItems.value = [];
    skipIncomingItems.value = result.incoming_locally_deleted.map((item) => ({
      module: item.module,
      entity_id: item.entity_id,
    }));
  } catch (err) {
    preview.value = null;
    bundlePath.value = "";
    discardItems.value = [];
    skipIncomingItems.value = [];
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

async function handlePickBundle() {
  if (!isTauriRuntime()) return;
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Seleccionar paquete .dsbundle",
    filters: [{ name: "Kiroku Bundle", extensions: ["dsbundle", "zip"] }],
  });
  if (typeof selected !== "string" || !selected) return;
  lastReport.value = null;
  await runPreview(selected);
}

watch(
  () => ui.vaultVisible,
  () => {
    if (bundlePath.value) {
      void runPreview(bundlePath.value);
    }
  },
);

async function handleImport() {
  if (!isTauriRuntime() || !bundlePath.value) return;
  importing.value = true;
  progressPercent.value = 5;
  progressStage.value = "Iniciando importación...";
  try {
    const report = await bundleImport(
      bundlePath.value,
      strategy.value,
      discardItems.value,
      ui.vaultVisible,
      skipIncomingItems.value,
    );
    lastReport.value = report;

    await Promise.all([
      core.loadCoreData(),
      tech.initTech(),
      media.initMedia(),
      links.initLinks(),
      notes.initNotes(),
      vault.initVault(),
    ]);
    await runPreview(bundlePath.value);

    const totalImported =
      report.tech_imported +
      report.media_imported +
      (report.links_imported ?? 0) +
      (report.notes_imported ?? 0) +
      report.vault_imported;
    const trashPart =
      report.moved_to_trash > 0 ? ` · ${report.moved_to_trash} enviado(s) a Papelera` : "";
    const skippedDelPart =
      report.skipped_locally_deleted > 0
        ? ` · ${report.skipped_locally_deleted} omitido(s) (eliminados localmente)`
        : "";
    toast.add({
      severity: "success",
      summary: "Importación completada",
      detail: `${totalImported} registro(s) importados, ${report.attachments_restored} AVIF restaurados${trashPart}${skippedDelPart}.`,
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
        Inspecciona el contenido antes de importar, elige la estrategia ante conflictos y reconcilia registros ausentes de forma segura.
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

    <!-- Manifest Preview + Reconciliation -->
    <div
      v-if="preview && manifest"
      class="flex flex-col gap-3 rounded-xl border border-surface-200 bg-surface-50/70 p-4 text-xs dark:border-surface-800 dark:bg-surface-950/60"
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

      <div :class="['grid grid-cols-2 gap-2 sm:grid-cols-4', ui.vaultVisible ? 'lg:grid-cols-7' : 'lg:grid-cols-6']">
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Tech snippets</p>
          <p class="text-sm font-bold">{{ manifest.counts.tech_snippets }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Fichas Media</p>
          <p class="text-sm font-bold">{{ manifest.counts.media_items }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Recursos</p>
          <p class="text-sm font-bold">{{ manifest.counts.links ?? 0 }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[10px] text-surface-400">Notas</p>
          <p class="text-sm font-bold">{{ manifest.counts.notes ?? 0 }}</p>
        </div>
        <div
          v-if="ui.vaultVisible"
          class="rounded-lg border border-surface-200 bg-surface-0 px-2.5 py-2 dark:border-surface-800 dark:bg-surface-900"
        >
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

      <!-- Compact Delta Summary Line -->
      <p class="text-[11px] font-medium">
        <span
          v-if="preview.new_items_count > 0"
          class="text-emerald-700 dark:text-emerald-300"
        >
          +{{ preview.new_items_count }} registro(s) nuevos para agregar
        </span>
        <span
          v-else-if="!hasReconciliationAlerts"
          class="text-surface-500 dark:text-surface-400"
        >
          Sin diferencias pendientes
        </span>
        <span v-else class="text-surface-500 dark:text-surface-400">
          Sin registros nuevos · revisa las alertas de reconciliación abajo
        </span>
      </p>

      <!-- Custom Scope Info Notice -->
      <div
        v-if="manifest.scope === 'custom'"
        class="flex items-start gap-2 rounded-lg border border-sky-500/30 bg-sky-500/8 px-3 py-2 text-[11px] text-sky-800 dark:text-sky-200"
      >
        <Info class="mt-0.5 h-3.5 w-3.5 shrink-0 text-sky-500" />
        <span>
          Paquete de selección personalizada: solo agregará o actualizará las fichas incluidas sin afectar el resto de tu biblioteca.
        </span>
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

      <!-- Incoming Locally Deleted Reconciliation Panel (Direction 2) -->
      <BundleIncomingDeletedPanel
        v-if="preview.incoming_locally_deleted.length > 0"
        v-model="skipIncomingItems"
        :preview="preview"
      />

      <!-- Missing Local Items Reconciliation Panel (Direction 1) -->
      <BundleReconciliationPanel
        v-if="preview.reconciliation_supported && preview.missing_local_items.length > 0"
        v-model="discardItems"
        :preview="preview"
      />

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
        Recursos: <strong>{{ lastReport.links_imported ?? 0 }}</strong> imp. ({{ lastReport.links_skipped ?? 0 }} om.) ·
        Notas: <strong>{{ lastReport.notes_imported ?? 0 }}</strong> imp. ({{ lastReport.notes_skipped ?? 0 }} om.) ·
        <template v-if="ui.vaultVisible">
          Vault: <strong>{{ lastReport.vault_imported }}</strong> imp. ({{ lastReport.vault_skipped }} om.) ·
        </template>
        Tags: <strong>{{ lastReport.tags_imported }}</strong> ·
        AVIF restaurados: <strong>{{ lastReport.attachments_restored }}</strong>
        <template v-if="lastReport.moved_to_trash > 0">
          · Enviados a Papelera: <strong>{{ lastReport.moved_to_trash }}</strong>
        </template>
        <template v-if="lastReport.skipped_locally_deleted > 0">
          · Omitidos (borrados localmente): <strong>{{ lastReport.skipped_locally_deleted }}</strong>
        </template>
      </p>
    </div>
  </section>
</template>
