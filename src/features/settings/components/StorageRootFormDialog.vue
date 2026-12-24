<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import Textarea from "primevue/textarea";
import { FolderOpen } from "@lucide/vue";

import type {
  StorageLocationType,
  StorageRoot,
  StorageRootInput,
} from "@/types/core";
import { isTauriRuntime } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";

const props = defineProps<{
  visible: boolean;
  editingRoot: StorageRoot | null;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const core = useCoreStore();
const toast = useToast();
const saving = ref(false);

const locationOptions: { label: string; value: StorageLocationType }[] = [
  { label: "PC local", value: "pc" },
  { label: "Servidor / NAS", value: "server" },
  { label: "Disco externo", value: "external" },
];

const form = reactive({
  name: "",
  location_type: "pc" as StorageLocationType,
  path_windows: "",
  path_linux: "",
  notes: "",
});

const isEditing = computed(() => props.editingRoot !== null);

watch(
  () => [props.visible, props.editingRoot] as const,
  ([isOpen, root]) => {
    if (!isOpen) return;
    form.name = root?.name ?? "";
    form.location_type = root?.location_type ?? "pc";
    form.path_windows = root?.path_windows ?? "";
    form.path_linux = root?.path_linux ?? "";
    form.notes = root?.notes ?? "";
  },
  { immediate: true },
);

async function pickFolderFor(target: "windows" | "linux") {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "El selector nativo de carpetas requiere la ventana de escritorio.",
      life: 3000,
    });
    return;
  }
  const picked = await open({
    directory: true,
    multiple: false,
    title: "Seleccionar carpeta raíz",
  });
  if (typeof picked !== "string" || !picked) return;
  if (target === "windows") {
    form.path_windows = picked;
  } else {
    form.path_linux = picked;
  }
}

function normalizeOpt(val: string): string | null {
  const trimmed = val.trim();
  return trimmed.length > 0 ? trimmed : null;
}

async function handleSubmit() {
  if (!form.name.trim()) {
    toast.add({
      severity: "warn",
      summary: "Nombre requerido",
      detail: "Asigna un nombre identificador a la raíz de almacenamiento.",
      life: 3000,
    });
    return;
  }

  saving.value = true;
  try {
    const payload: StorageRootInput = {
      name: form.name.trim(),
      location_type: form.location_type,
      path_windows: normalizeOpt(form.path_windows),
      path_linux: normalizeOpt(form.path_linux),
      notes: normalizeOpt(form.notes),
    };
    await core.saveStorageRoot(payload, props.editingRoot?.id);
    toast.add({
      severity: "success",
      summary: isEditing.value ? "Raíz actualizada" : "Raíz creada",
      detail: payload.name,
      life: 2500,
    });
    emit("update:visible", false);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando raíz",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    :header="isEditing ? 'Editar raíz de almacenamiento' : 'Nueva raíz de almacenamiento'"
    class="w-full max-w-lg"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <form class="flex flex-col gap-3.5" @submit.prevent="handleSubmit">
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Nombre <span class="text-rose-500">*</span>
          </label>
          <InputText v-model="form.name" size="small" placeholder="Ej. PC Juegos D" autofocus />
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Tipo de ubicación
          </label>
          <Select
            v-model="form.location_type"
            :options="locationOptions"
            option-label="label"
            option-value="value"
            size="small"
          />
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Ruta Windows
        </label>
        <div class="flex gap-1.5">
          <InputText
            v-model="form.path_windows"
            size="small"
            placeholder="Ej. D:\Descargas\Juegos"
            class="flex-1 font-mono !text-xs"
          />
          <Button
            type="button"
            size="small"
            severity="secondary"
            outlined
            v-tooltip.top="'Elegir carpeta'"
            @click="pickFolderFor('windows')"
          >
            <template #icon>
              <FolderOpen class="h-3.5 w-3.5" />
            </template>
          </Button>
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Ruta Linux
        </label>
        <div class="flex gap-1.5">
          <InputText
            v-model="form.path_linux"
            size="small"
            placeholder="Ej. /mnt/servidor/juegos"
            class="flex-1 font-mono !text-xs"
          />
          <Button
            type="button"
            size="small"
            severity="secondary"
            outlined
            v-tooltip.top="'Elegir carpeta'"
            @click="pickFolderFor('linux')"
          >
            <template #icon>
              <FolderOpen class="h-3.5 w-3.5" />
            </template>
          </Button>
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Notas
        </label>
        <Textarea
          v-model="form.notes"
          rows="2"
          auto-resize
          placeholder="Opcional: detalles de montaje, disco o respaldo..."
          class="!text-xs"
        />
      </div>

      <div class="mt-2 flex justify-end gap-2">
        <Button
          type="button"
          size="small"
          severity="secondary"
          text
          label="Cancelar"
          @click="emit('update:visible', false)"
        />
        <Button
          type="submit"
          size="small"
          :label="isEditing ? 'Guardar cambios' : 'Crear raíz'"
          :loading="saving"
        />
      </div>
    </form>
  </Dialog>
</template>
