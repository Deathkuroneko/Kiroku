<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";

import type { LinkFolderDto } from "@/types/links";
import { useLinksStore } from "@/stores/useLinksStore";
import { TAG_COLORS } from "@/shared/constants/tagColors";

const props = defineProps<{
  visible: boolean;
  editingFolder: LinkFolderDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
}>();

const links = useLinksStore();
const toast = useToast();

const name = ref("");
const color = ref<string | null>(null);
const saving = ref(false);

const dialogHeader = computed(() =>
  props.editingFolder ? "Editar carpeta" : "Nueva carpeta de recursos",
);

watch(
  () => props.visible,
  (open) => {
    if (!open) return;
    name.value = props.editingFolder?.name ?? "";
    color.value = props.editingFolder?.color ?? null;
  },
);

async function handleSubmit() {
  const trimmed = name.value.trim();
  if (!trimmed) {
    toast.add({
      severity: "warn",
      summary: "Nombre obligatorio",
      detail: "Escribe un nombre para la carpeta.",
      life: 2500,
    });
    return;
  }

  saving.value = true;
  try {
    await links.saveFolder({
      id: props.editingFolder?.id ?? null,
      name: trimmed,
      color: color.value,
    });
    toast.add({
      severity: "success",
      summary: props.editingFolder ? "Carpeta actualizada" : "Carpeta creada",
      detail: trimmed,
      life: 2500,
    });
    emit("update:visible", false);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando carpeta",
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
    :header="dialogHeader"
    class="w-full max-w-md"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <form class="flex flex-col gap-4" @submit.prevent="handleSubmit">
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Nombre de la carpeta *
        </label>
        <InputText
          v-model="name"
          size="small"
          autofocus
          placeholder="Ej: IA Generativa, Utilidades Web, Referencias..."
          class="w-full"
        />
      </div>

      <div class="flex flex-col gap-2">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Color opcional
        </label>
        <div class="flex flex-wrap items-center gap-1.5">
          <button
            type="button"
            :class="[
              'cursor-pointer rounded-full border px-2.5 py-1 text-[11px] font-medium transition-all',
              color === null
                ? 'border-primary-500 bg-primary-500/12 text-primary-600 dark:text-primary-300'
                : 'border-surface-200 text-surface-600 hover:bg-surface-100 dark:border-surface-700 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="color = null"
          >
            Sin color
          </button>

          <button
            v-for="opt in TAG_COLORS"
            :key="opt.value"
            type="button"
            :title="opt.label"
            :class="[
              'flex cursor-pointer items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] font-medium transition-all',
              color === opt.value
                ? 'border-primary-500 ring-2 ring-primary-500/30 ' + opt.badgeClass
                : 'border-surface-200 text-surface-600 hover:bg-surface-100 dark:border-surface-700 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="color = opt.value"
          >
            <span :class="['h-2 w-2 rounded-full', opt.dotClass]" />
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="flex justify-end gap-2 pt-2">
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
          :label="editingFolder ? 'Guardar cambios' : 'Crear carpeta'"
          :loading="saving"
        />
      </div>
    </form>
  </Dialog>
</template>
