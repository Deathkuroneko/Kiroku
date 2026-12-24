<script setup lang="ts">
import { ref } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import { AlertTriangle, ChevronDown, ChevronRight, Trash2 } from "@lucide/vue";

import { isTauriRuntime, resetAllLibraryData } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useSearchStore } from "@/stores/useSearchStore";
import { useTechStore } from "@/stores/useTechStore";
import { useMediaStore } from "@/stores/useMediaStore";
import { useVaultStore } from "@/stores/useVaultStore";

const toast = useToast();
const core = useCoreStore();
const search = useSearchStore();
const tech = useTechStore();
const media = useMediaStore();
const vault = useVaultStore();

const sectionOpen = ref(false);
const dialogOpen = ref(false);
const confirmPhrase = ref("");
const resetting = ref(false);

function openResetDialog() {
  confirmPhrase.value = "";
  dialogOpen.value = true;
}

async function handleConfirmReset() {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "Solo disponible dentro de la ventana nativa de Kiroku.",
      life: 3000,
    });
    return;
  }

  resetting.value = true;
  try {
    const filesRemoved = await resetAllLibraryData(confirmPhrase.value);
    search.clearSearch();
    tech.selectAll();
    media.selectAll();
    vault.resetFilters();

    await Promise.all([
      core.loadCoreData(),
      tech.initTech(),
      media.initMedia(),
      vault.initVault(),
    ]);

    dialogOpen.value = false;
    toast.add({
      severity: "success",
      summary: "Base de datos reiniciada",
      detail: `Todos los datos de biblioteca fueron eliminados (${filesRemoved} archivo(s) AVIF limpiados). Tu tema y PIN se conservaron.`,
      life: 4500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error reiniciando datos",
      detail: err instanceof Error ? err.message : String(err),
      life: 4500,
    });
  } finally {
    resetting.value = false;
  }
}
</script>

<template>
  <section
    class="rounded-xl border border-rose-500/30 bg-surface-0 dark:border-rose-500/30 dark:bg-surface-900"
  >
    <button
      type="button"
      class="flex w-full cursor-pointer items-center justify-between px-5 py-3.5 text-left text-xs font-semibold text-rose-600 hover:text-rose-700 dark:text-rose-400 dark:hover:text-rose-300"
      @click="sectionOpen = !sectionOpen"
    >
      <span class="flex items-center gap-2">
        <AlertTriangle class="h-4 w-4 shrink-0" />
        Zona de peligro
      </span>
      <ChevronDown v-if="sectionOpen" class="h-4 w-4" />
      <ChevronRight v-else class="h-4 w-4" />
    </button>

    <div
      v-if="sectionOpen"
      class="flex flex-wrap items-center justify-between gap-3 border-t border-rose-500/20 p-5"
    >
      <div class="min-w-0 flex-1">
        <h4 class="text-xs font-semibold text-surface-900 dark:text-surface-100">
          Reiniciar biblioteca (empezar en limpio)
        </h4>
        <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
          Elimina definitivamente todos los datos de Tech, Media, Vault, Tags, Rutas de almacenamiento e imágenes AVIF. Conserva únicamente tus preferencias de tema y PIN.
        </p>
      </div>

      <Button
        size="small"
        severity="danger"
        outlined
        label="Limpiar base de datos (empezar en limpio)"
        @click="openResetDialog"
      >
        <template #icon>
          <Trash2 class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <Dialog
      v-model:visible="dialogOpen"
      modal
      header="Confirmar reinicio total"
      class="w-full max-w-md"
    >
      <form class="flex flex-col gap-3.5" @submit.prevent="handleConfirmReset">
        <p class="text-xs leading-relaxed text-surface-600 dark:text-surface-300">
          Esta acción eliminará <strong>permanentemente</strong> todos tus espacios, secciones, temas, snippets, bibliotecas, fichas Media, registros de Vault, tags, rutas e imágenes AVIF.
        </p>

        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
            Escribe <code class="rounded bg-rose-500/15 px-1.5 py-0.5 font-mono font-bold text-rose-600 dark:text-rose-400">REINICIAR</code> para confirmar:
          </label>
          <InputText
            v-model="confirmPhrase"
            size="small"
            placeholder="REINICIAR"
            autocomplete="off"
            autofocus
          />
        </div>

        <div class="flex justify-end gap-2 pt-1">
          <Button type="button" size="small" severity="secondary" text label="Cancelar" @click="dialogOpen = false" />
          <Button
            type="submit"
            size="small"
            severity="danger"
            label="Eliminar todo"
            :disabled="confirmPhrase !== 'REINICIAR'"
            :loading="resetting"
          >
            <template #icon>
              <Trash2 class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </form>
    </Dialog>
  </section>
</template>
