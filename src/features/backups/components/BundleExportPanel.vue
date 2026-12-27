<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { save } from "@tauri-apps/plugin-dialog";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Checkbox from "primevue/checkbox";
import ProgressBar from "primevue/progressbar";
import {
  Archive,
  CheckCircle2,
  Code2,
  Download,
  Film,
  Link2,
  ListChecks,
  NotebookPen,
  ShieldCheck,
} from "@lucide/vue";

import type { BundleExportReport, BundleScope } from "@/types/backup";
import { bundleExport, isTauriRuntime, onBackupProgress } from "@/api";
import { useUiStore } from "@/stores/useUiStore";
import SelectivePickerDialog from "@/features/backups/components/SelectivePickerDialog.vue";

const ui = useUiStore();
const toast = useToast();

const scope = ref<BundleScope>("all");
const includeImages = ref(true);
const pickerOpen = ref(false);

const selectedTechIds = ref<string[]>([]);
const selectedMediaIds = ref<string[]>([]);
const selectedLinkIds = ref<string[]>([]);
const selectedNoteIds = ref<string[]>([]);
const selectedVaultIds = ref<string[]>([]);

const exporting = ref(false);
const progressPercent = ref(0);
const progressStage = ref("");
const lastReport = ref<BundleExportReport | null>(null);

let unlistenProgress: UnlistenFn | null = null;

watch(
  () => ui.vaultVisible,
  (visible) => {
    if (!visible) {
      if (scope.value === "vault") scope.value = "all";
      selectedVaultIds.value = [];
    }
  },
);

const scopeOptions = computed(() => {
  const base: { value: BundleScope; label: string; desc: string; icon: typeof Archive }[] = [
    {
      value: "all",
      label: "Biblioteca completa",
      desc: ui.vaultVisible
        ? "Tech, Media, Recursos, Notas y Vault"
        : "Tech, Media, Recursos y Notas (Vault oculto)",
      icon: Archive,
    },
    { value: "tech", label: "Solo Tech", desc: "Espacios, secciones, temas y snippets", icon: Code2 },
    { value: "media", label: "Solo Media", desc: "Bibliotecas, colecciones y fichas", icon: Film },
    { value: "links", label: "Solo Recursos", desc: "Carpetas, enlaces, notas y tags", icon: Link2 },
    { value: "notes", label: "Solo Notas", desc: "Temas, subtemas, Markdown e imágenes", icon: NotebookPen },
  ];
  if (ui.vaultVisible) {
    base.push({ value: "vault", label: "Solo Vault", desc: "Registros privados y raíces", icon: ShieldCheck });
  }
  base.push({
    value: "custom",
    label: "Selección personalizada",
    desc: "Elige fichas puntuales con sus padres y tags",
    icon: ListChecks,
  });
  return base;
});

const customTotal = computed(
  () =>
    selectedTechIds.value.length +
    selectedMediaIds.value.length +
    selectedLinkIds.value.length +
    selectedNoteIds.value.length +
    selectedVaultIds.value.length,
);

function todayStamp(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

function handleApplySelection(payload: {
  techIds: string[];
  mediaIds: string[];
  linkIds: string[];
  noteIds: string[];
  vaultIds: string[];
}) {
  selectedTechIds.value = payload.techIds;
  selectedMediaIds.value = payload.mediaIds;
  selectedLinkIds.value = payload.linkIds;
  selectedNoteIds.value = payload.noteIds;
  selectedVaultIds.value = payload.vaultIds;
}

async function handleExport() {
  if (!isTauriRuntime()) return;
  if (scope.value === "custom" && customTotal.value === 0) {
    toast.add({
      severity: "warn",
      summary: "Selección vacía",
      detail: "Elige al menos una ficha antes de exportar.",
      life: 3200,
    });
    return;
  }

  const outputPath = await save({
    defaultPath: `kiroku-${todayStamp()}.dsbundle`,
    filters: [{ name: "Kiroku Bundle", extensions: ["dsbundle"] }],
    title: "Guardar paquete portátil .dsbundle",
  });
  if (!outputPath) return;

  exporting.value = true;
  progressPercent.value = 5;
  progressStage.value = "Iniciando exportación...";
  try {
    const report = await bundleExport({
      scope: scope.value,
      include_vault: ui.vaultVisible,
      include_images: includeImages.value,
      tech_snippet_ids: selectedTechIds.value,
      media_item_ids: selectedMediaIds.value,
      link_ids: selectedLinkIds.value,
      note_ids: selectedNoteIds.value,
      vault_item_ids: ui.vaultVisible ? selectedVaultIds.value : [],
      output_path: outputPath,
    });
    lastReport.value = report;
    toast.add({
      severity: "success",
      summary: "Paquete .dsbundle exportado",
      detail: `${(report.file_size_bytes / (1024 * 1024)).toFixed(2)} MB · ${report.images_packed} imagen(es) AVIF.`,
      life: 4000,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error exportando .dsbundle",
      detail: err instanceof Error ? err.message : String(err),
      life: 4500,
    });
  } finally {
    exporting.value = false;
  }
}

onMounted(async () => {
  if (!isTauriRuntime()) return;
  unlistenProgress = await onBackupProgress((payload) => {
    if (exporting.value) {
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
        Exportar paquete portátil (.dsbundle)
      </h2>
      <p class="mt-1 text-xs text-surface-500 dark:text-surface-400">
        Empaqueta datos y adjuntos AVIF en un único archivo portable para mover entre PCs o compartir subconjuntos.
      </p>
    </div>

    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
      <button
        v-for="opt in scopeOptions"
        :key="opt.value"
        type="button"
        :class="[
          'flex cursor-pointer flex-col gap-1 rounded-xl border p-3 text-left transition-all',
          scope === opt.value
            ? 'border-primary-500 bg-primary-500/10 text-primary-700 dark:text-primary-300'
            : 'border-surface-200 bg-surface-50/70 text-surface-700 hover:bg-surface-100 dark:border-surface-800 dark:bg-surface-950/50 dark:text-surface-200 dark:hover:bg-surface-800/70',
        ]"
        @click="scope = opt.value"
      >
        <span class="flex items-center gap-1.5 text-xs font-semibold">
          <component :is="opt.icon" class="h-3.5 w-3.5 shrink-0" />
          {{ opt.label }}
        </span>
        <span class="text-[11px] opacity-75">{{ opt.desc }}</span>
      </button>
    </div>

    <div
      v-if="scope === 'custom'"
      class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-surface-200 bg-surface-50/80 px-3.5 py-2.5 text-xs dark:border-surface-800 dark:bg-surface-950/60"
    >
      <span class="text-surface-600 dark:text-surface-300">
        Seleccionado: <strong>{{ selectedTechIds.length }}</strong> Tech ·
        <strong>{{ selectedMediaIds.length }}</strong> Media ·
        <strong>{{ selectedLinkIds.length }}</strong> Recursos ·
        <strong>{{ selectedNoteIds.length }}</strong> Notas
        <template v-if="ui.vaultVisible">
          · <strong>{{ selectedVaultIds.length }}</strong> Vault
        </template>
      </span>
      <Button size="small" severity="secondary" outlined label="Elegir fichas..." @click="pickerOpen = true">
        <template #icon>
          <ListChecks class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <label class="flex cursor-pointer items-center gap-2 text-xs font-medium text-surface-700 dark:text-surface-200">
      <Checkbox v-model="includeImages" binary input-id="bundle-include-images" />
      <span>Incluir imágenes AVIF (almacenadas sin recompresión extra)</span>
    </label>

    <div class="flex items-center gap-2">
      <Button size="small" label="Exportar .dsbundle" :loading="exporting" @click="handleExport">
        <template #icon>
          <Download class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <div v-if="exporting" class="space-y-1.5">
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
        Paquete generado ({{ (lastReport.file_size_bytes / (1024 * 1024)).toFixed(2) }} MB)
      </div>
      <p class="truncate font-mono text-[11px] opacity-85">{{ lastReport.output_path }}</p>
      <p class="text-[11px]">
        Tech: <strong>{{ lastReport.manifest.counts.tech_snippets }}</strong> · Media:
        <strong>{{ lastReport.manifest.counts.media_items }}</strong> · Recursos:
        <strong>{{ lastReport.manifest.counts.links ?? 0 }}</strong> · Notas:
        <strong>{{ lastReport.manifest.counts.notes ?? 0 }}</strong> · Vault:
        <strong>{{ lastReport.manifest.counts.vault_items }}</strong> · Tags:
        <strong>{{ lastReport.manifest.counts.tags }}</strong> · Imágenes AVIF:
        <strong>{{ lastReport.images_packed }}</strong>
      </p>
    </div>

    <SelectivePickerDialog
      v-model:visible="pickerOpen"
      :tech-ids="selectedTechIds"
      :media-ids="selectedMediaIds"
      :link-ids="selectedLinkIds"
      :note-ids="selectedNoteIds"
      :vault-ids="selectedVaultIds"
      @apply="handleApplySelection"
    />
  </section>
</template>
