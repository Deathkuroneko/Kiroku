<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import {
  ChevronDown,
  ChevronRight,
  Eye,
  EyeOff,
  FolderOpen,
  Moon,
  Sparkles,
  Sun,
  Wrench,
} from "@lucide/vue";

import type { Attachment, AttachmentCategory } from "@/types/core";
import { isTauriRuntime, openAppDataDir, sweepOrphanAttachments } from "@/api";
import { useUiStore, type DefaultStartView, type UiScale } from "@/stores/useUiStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import CoverUploader from "@/shared/components/CoverUploader.vue";
import VaultPinSettingsSection from "@/features/settings/components/VaultPinSettingsSection.vue";
import DangerZoneResetSection from "@/features/settings/components/DangerZoneResetSection.vue";

const ui = useUiStore();
const toast = useToast();
const { assetBaseDir, ensureBaseDir } = useAssetUrl();

const diagOpen = ref(false);
const diagCategory = ref<AttachmentCategory>("media");
const diagAttachment = ref<Attachment | null>(null);
const sweepingOrphans = ref(false);

const categories: AttachmentCategory[] = ["tech", "media", "vault"];
const scaleOptions: { value: UiScale; label: string }[] = [
  { value: 90, label: "90% Compacto" },
  { value: 100, label: "100% Normal" },
  { value: 110, label: "110% Grande" },
  { value: 120, label: "120% Muy grande" },
];
const startViewOptions: { value: DefaultStartView; label: string }[] = [
  { value: "tech", label: "Tech" },
  { value: "media", label: "Media" },
  { value: "links", label: "Recursos" },
  { value: "notes", label: "Notas" },
  { value: "overview", label: "Resumen" },
];

async function handleSweepOrphans() {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "Solo disponible dentro de la ventana nativa de Kiroku.",
      life: 3000,
    });
    return;
  }
  sweepingOrphans.value = true;
  try {
    const report = await sweepOrphanAttachments();
    if (report.files_removed === 0 && report.db_rows_removed === 0) {
      toast.add({
        severity: "info",
        summary: "Almacenamiento limpio",
        detail: "No se encontraron imágenes huérfanas para eliminar.",
        life: 3200,
      });
    } else {
      const mb = (report.bytes_freed / (1024 * 1024)).toFixed(2);
      toast.add({
        severity: "success",
        summary: "Limpieza completada",
        detail: `${report.files_removed} archivo(s) y ${report.db_rows_removed} registro(s) eliminados (${mb} MB liberados).`,
        life: 4500,
      });
    }
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error limpiando imágenes huérfanas",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    sweepingOrphans.value = false;
  }
}

async function handleOpenDataDir() {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "Solo disponible dentro de la ventana nativa de Kiroku.",
      life: 3000,
    });
    return;
  }
  try {
    await openAppDataDir();
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo abrir la carpeta",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

onMounted(() => {
  void ensureBaseDir();
});
</script>

<template>
  <div class="flex flex-col gap-4">
    <!-- Theme Selection -->
    <section
      class="flex flex-col gap-3 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
    >
      <div>
        <h3 class="text-sm font-semibold">Apariencia</h3>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          El tema elegido se guarda automáticamente en la configuración local de Kiroku.
        </p>
      </div>

      <div class="flex flex-wrap gap-2.5">
        <button
          type="button"
          :class="[
            'flex cursor-pointer items-center gap-2.5 rounded-xl border px-4 py-2.5 text-xs font-medium transition-all',
            ui.isDark
              ? 'border-primary-500 bg-primary-500/12 text-primary-600 dark:text-primary-300'
              : 'border-surface-200 bg-surface-50 text-surface-700 hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300',
          ]"
          @click="ui.setTheme('dark')"
        >
          <Moon class="h-4 w-4" />
          Modo Oscuro (por defecto)
        </button>

        <button
          type="button"
          :class="[
            'flex cursor-pointer items-center gap-2.5 rounded-xl border px-4 py-2.5 text-xs font-medium transition-all',
            !ui.isDark
              ? 'border-primary-500 bg-primary-500/12 text-primary-600 dark:text-primary-300'
              : 'border-surface-200 bg-surface-50 text-surface-700 hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300',
          ]"
          @click="ui.setTheme('light')"
        >
          <Sun class="h-4 w-4" />
          Modo Claro
        </button>
      </div>

      <div class="border-t border-surface-200 pt-3.5 dark:border-surface-800">
        <p class="text-xs font-semibold text-surface-800 dark:text-surface-100">
          Escala de interfaz / tamaño de texto
        </p>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          Ajusta el tamaño proporcional de toda la interfaz según la resolución de tu monitor.
        </p>
        <div class="mt-2.5 inline-flex flex-wrap gap-1.5 rounded-xl border border-surface-200 bg-surface-100/80 p-1 dark:border-surface-800 dark:bg-surface-950/70">
          <button
            v-for="opt in scaleOptions"
            :key="opt.value"
            type="button"
            :class="[
              'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
              ui.uiScale === opt.value
                ? 'bg-surface-0 text-primary-600 shadow-xs dark:bg-surface-800 dark:text-primary-300'
                : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
            ]"
            @click="ui.setUiScale(opt.value)"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="border-t border-surface-200 pt-3.5 dark:border-surface-800">
        <p class="text-xs font-semibold text-surface-800 dark:text-surface-100">
          Pantalla de inicio
        </p>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          Elige qué sección se abrirá automáticamente al iniciar Kiroku.
        </p>
        <div class="mt-2.5 inline-flex flex-wrap gap-1.5 rounded-xl border border-surface-200 bg-surface-100/80 p-1 dark:border-surface-800 dark:bg-surface-950/70">
          <button
            v-for="opt in startViewOptions"
            :key="opt.value"
            type="button"
            :class="[
              'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
              ui.defaultStartView === opt.value
                ? 'bg-surface-0 text-primary-600 shadow-xs dark:bg-surface-800 dark:text-primary-300'
                : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
            ]"
            @click="ui.setDefaultStartView(opt.value)"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>
    </section>

    <!-- Privacy Mode & Optional Vault PIN -->
    <section
      class="flex flex-col gap-3.5 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
    >
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h3 class="text-sm font-semibold">Modo Privacidad (Vault)</h3>
          <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
            Oculta el módulo Vault del menú lateral y lo excluye del buscador global. Atajo rápido:
            <kbd class="rounded border border-surface-300 px-1.5 py-0.5 font-mono text-[11px] dark:border-surface-700">
              Ctrl+Shift+H
            </kbd>
          </p>
        </div>

        <Button
          size="small"
          :severity="ui.vaultVisible ? 'secondary' : 'warn'"
          :outlined="!ui.vaultVisible"
          :label="ui.vaultVisible ? 'Ocultar Vault ahora' : 'Mostrar Vault'"
          @click="ui.toggleVaultVisibility()"
        >
          <template #icon>
            <EyeOff v-if="!ui.vaultVisible" class="h-3.5 w-3.5 shrink-0" />
            <Eye v-else class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>

      <VaultPinSettingsSection />
    </section>

    <!-- App Data Folder -->
    <section
      class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
    >
      <div class="min-w-0 flex-1">
        <h3 class="text-sm font-semibold">Carpeta de datos local</h3>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          Ubicación donde Kiroku guarda <code>kiroku.db</code> y las imágenes en <code>attachments/</code>.
        </p>
        <p
          class="mt-2 truncate rounded-lg border border-surface-200 bg-surface-50 px-3 py-1.5 font-mono text-[11px] text-surface-700 dark:border-surface-800 dark:bg-surface-950 dark:text-surface-200"
        >
          {{ assetBaseDir || "Disponible al ejecutar dentro de la app de escritorio" }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          size="small"
          severity="secondary"
          outlined
          label="Limpiar imágenes huérfanas"
          :loading="sweepingOrphans"
          @click="handleSweepOrphans"
        >
          <template #icon>
            <Sparkles class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button
          size="small"
          severity="secondary"
          outlined
          label="Abrir carpeta de datos"
          @click="handleOpenDataDir"
        >
          <template #icon>
            <FolderOpen class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </section>

    <!-- Collapsible AVIF Diagnostic Section -->
    <section
      class="rounded-xl border border-surface-200 bg-surface-0 dark:border-surface-800 dark:bg-surface-900"
    >
      <button
        type="button"
        class="flex w-full cursor-pointer items-center justify-between px-5 py-3.5 text-left text-xs font-medium text-surface-600 hover:text-surface-900 dark:text-surface-300 dark:hover:text-surface-100"
        @click="diagOpen = !diagOpen"
      >
        <span class="flex items-center gap-2">
          <Wrench class="h-4 w-4 text-surface-400" />
          Diagnóstico del motor AVIF (prueba de CoverUploader)
        </span>
        <ChevronDown v-if="diagOpen" class="h-4 w-4" />
        <ChevronRight v-else class="h-4 w-4" />
      </button>

      <div
        v-if="diagOpen"
        class="flex flex-col gap-3 border-t border-surface-200 p-5 dark:border-surface-800"
      >
        <div class="flex items-center gap-1.5">
          <span class="text-xs text-surface-500">Categoría de prueba:</span>
          <button
            v-for="cat in categories"
            :key="cat"
            type="button"
            :class="[
              'cursor-pointer rounded-md px-2.5 py-1 text-xs font-medium uppercase transition-colors',
              diagCategory === cat
                ? 'bg-primary-500 text-white'
                : 'bg-surface-100 text-surface-600 dark:bg-surface-800 dark:text-surface-300',
            ]"
            @click="diagCategory = cat"
          >
            {{ cat }}
          </button>
        </div>

        <CoverUploader v-model="diagAttachment" :category="diagCategory" label="Portada de prueba" />

        <div
          v-if="diagAttachment"
          class="rounded-lg border border-surface-200 bg-surface-50 p-3 font-mono text-[11px] text-surface-600 dark:border-surface-800 dark:bg-surface-950 dark:text-surface-300"
        >
          ID: {{ diagAttachment.id }} · {{ diagAttachment.width ?? "?" }}×{{ diagAttachment.height ?? "?" }} ·
          {{ diagAttachment.relative_path }}
        </div>
      </div>
    </section>

    <DangerZoneResetSection />
  </div>
</template>
