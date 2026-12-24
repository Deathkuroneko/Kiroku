<script setup lang="ts">
import { ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Checkbox from "primevue/checkbox";
import InputText from "primevue/inputtext";
import {
  AlertTriangle,
  CheckCircle2,
  FileJson,
  FolderOpen,
  Import,
} from "@lucide/vue";

import type { ImportV1Summary } from "@/types/core";
import { importLegacyV1, isTauriRuntime } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";

const core = useCoreStore();
const toast = useToast();

const jsonPath = ref("");
const attachmentsDir = ref("");
const replaceExistingLegacy = ref(true);
const importing = ref(false);
const summary = ref<ImportV1Summary | null>(null);

async function pickJsonFile() {
  if (!isTauriRuntime()) return;
  const picked = await open({
    multiple: false,
    directory: false,
    title: "Seleccionar snippets.json de DevSnippets v1.x",
    filters: [{ name: "JSON", extensions: ["json"] }],
  });
  if (typeof picked === "string" && picked) {
    jsonPath.value = picked;
  }
}

async function pickAttachmentsDir() {
  if (!isTauriRuntime()) return;
  const picked = await open({
    multiple: false,
    directory: true,
    title: "Seleccionar carpeta attachments (opcional)",
  });
  if (typeof picked === "string" && picked) {
    attachmentsDir.value = picked;
  }
}

async function runImport() {
  if (!jsonPath.value.trim()) {
    toast.add({
      severity: "warn",
      summary: "Archivo requerido",
      detail: "Selecciona primero el archivo snippets.json.",
      life: 3000,
    });
    return;
  }
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "La importación nativa solo funciona dentro de Kiroku escritorio.",
      life: 3500,
    });
    return;
  }

  importing.value = true;
  summary.value = null;
  try {
    const result = await importLegacyV1(
      jsonPath.value.trim(),
      attachmentsDir.value.trim() || null,
      replaceExistingLegacy.value,
    );
    summary.value = result;
    await core.loadCoreData();
    toast.add({
      severity: result.warnings.length > 0 ? "warn" : "success",
      summary: "Importación completada",
      detail: `${result.tech_snippets_imported} snippets Tech, ${result.media_items_imported} fichas Media y ${result.images_linked} imágenes vinculadas.`,
      life: 4500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error en la importación",
      detail: err instanceof Error ? err.message : String(err),
      life: 5000,
    });
  } finally {
    importing.value = false;
  }
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <section
      class="flex flex-col gap-4 rounded-xl border border-surface-200 bg-surface-0 p-5 dark:border-surface-800 dark:bg-surface-900"
    >
      <div>
        <h3 class="text-sm font-semibold">Importar desde DevSnippets v1.x</h3>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          Migra tus tags globales, ramas Tech, bibliotecas Media y portadas AVIF/imagen (deduplicadas por SHA-256). Si dejas vacía la carpeta de adjuntos, se buscará automáticamente <code>attachments/</code> junto al JSON.
        </p>
      </div>

      <div class="grid grid-cols-1 gap-3.5 md:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Archivo <code>snippets.json</code> <span class="text-rose-500">*</span>
          </label>
          <div class="flex gap-1.5">
            <InputText
              v-model="jsonPath"
              size="small"
              placeholder="Ej. C:\Users\...\Documents\DevSnippets\snippets.json"
              class="flex-1 font-mono !text-xs"
            />
            <Button size="small" severity="secondary" outlined @click="pickJsonFile">
              <template #icon>
                <FileJson class="h-3.5 w-3.5" />
              </template>
            </Button>
          </div>
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Carpeta <code>attachments/</code> (opcional)
          </label>
          <div class="flex gap-1.5">
            <InputText
              v-model="attachmentsDir"
              size="small"
              placeholder="Automático si existe attachments/ junto al JSON"
              class="flex-1 font-mono !text-xs"
            />
            <Button size="small" severity="secondary" outlined @click="pickAttachmentsDir">
              <template #icon>
                <FolderOpen class="h-3.5 w-3.5" />
              </template>
            </Button>
          </div>
        </div>
      </div>

      <label class="flex cursor-pointer items-center gap-2 text-xs text-surface-700 dark:text-surface-200">
        <Checkbox v-model="replaceExistingLegacy" binary input-id="replace-legacy-chk" />
        <span>
          Reemplazar datos actuales de Tech y Media antes de importar (conserva Vault y Raíces)
        </span>
      </label>

      <div>
        <Button
          size="small"
          :label="importing ? 'Importando biblioteca...' : 'Iniciar importación v1'"
          :loading="importing"
          @click="runImport"
        >
          <template #icon>
            <Import class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </section>

    <section
      v-if="summary"
      class="flex flex-col gap-3 rounded-xl border border-emerald-500/30 bg-emerald-500/8 p-5 dark:border-emerald-400/25 dark:bg-emerald-400/10"
    >
      <div class="flex items-center gap-2 text-sm font-semibold text-emerald-700 dark:text-emerald-300">
        <CheckCircle2 class="h-4.5 w-4.5" />
        Resumen de importación
      </div>

      <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <div class="rounded-lg border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[11px] text-surface-500">Tags nuevos</p>
          <p class="text-lg font-bold">{{ summary.tags_imported }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[11px] text-surface-500">Snippets Tech</p>
          <p class="text-lg font-bold">{{ summary.tech_snippets_imported }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[11px] text-surface-500">Fichas Media</p>
          <p class="text-lg font-bold">{{ summary.media_items_imported }}</p>
        </div>
        <div class="rounded-lg border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900">
          <p class="text-[11px] text-surface-500">Imágenes vinculadas</p>
          <p class="text-lg font-bold">{{ summary.images_linked }}</p>
        </div>
      </div>

      <div
        v-if="summary.warnings.length > 0"
        class="rounded-lg border border-amber-500/35 bg-amber-500/12 p-3 text-xs text-amber-800 dark:text-amber-300"
      >
        <div class="mb-1.5 flex items-center gap-1.5 font-semibold">
          <AlertTriangle class="h-3.5 w-3.5 shrink-0" />
          Advertencias ({{ summary.warnings.length }})
        </div>
        <ul class="max-h-44 list-disc space-y-0.5 overflow-y-auto pl-4">
          <li v-for="(warn, idx) in summary.warnings" :key="idx">{{ warn }}</li>
        </ul>
      </div>
    </section>
  </div>
</template>
