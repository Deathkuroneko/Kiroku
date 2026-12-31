<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";

import type { Tag, TagInput } from "@/types/core";
import { useCoreStore } from "@/stores/useCoreStore";
import { TAG_COLORS } from "@/shared/constants/tagColors";
import TagBadge from "@/shared/components/TagBadge.vue";

const props = defineProps<{
  visible: boolean;
  editingTag: Tag | null;
  initialNameEs?: string;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
  saved: [tag: Tag];
}>();

const core = useCoreStore();
const confirm = useConfirm();
const toast = useToast();
const saving = ref(false);
const initialSnapshot = ref("");

const form = reactive({
  color: "blue",
  name_es: "",
  name_en: "",
  name_jp: "",
  name_romaji: "",
  aliases_text: "",
});

const isEditing = computed(() => props.editingTag !== null);
const currentSnapshot = computed(() => JSON.stringify(form));
const isDirty = computed(
  () => initialSnapshot.value !== "" && currentSnapshot.value !== initialSnapshot.value,
);

watch(
  () => [props.visible, props.editingTag, props.initialNameEs] as const,
  ([open, tag, initialName]) => {
    if (!open) return;
    form.color = tag?.color ?? "blue";
    form.name_es = tag?.name_es ?? initialName?.trim() ?? "";
    form.name_en = tag?.name_en ?? "";
    form.name_jp = tag?.name_jp ?? "";
    form.name_romaji = tag?.name_romaji ?? "";
    form.aliases_text = tag?.aliases_text ?? "";
    initialSnapshot.value = JSON.stringify(form);
  },
  { immediate: true },
);

function requestClose() {
  if (isDirty.value) {
    confirm.require({
      header: "Cambios sin guardar",
      message: "Tienes cambios sin guardar. ¿Descartar cambios?",
      acceptLabel: "Descartar",
      rejectLabel: "Seguir editando",
      acceptClass: "p-button-danger p-button-sm",
      rejectClass: "p-button-secondary p-button-text p-button-sm",
      accept: () => {
        emit("update:visible", false);
      },
    });
    return;
  }
  emit("update:visible", false);
}

function normalizeOpt(val: string): string | null {
  const trimmed = val.trim();
  return trimmed.length > 0 ? trimmed : null;
}

async function handleSubmit() {
  if (!form.name_es.trim()) {
    toast.add({
      severity: "warn",
      summary: "Nombre requerido",
      detail: "El nombre en español (ES) es obligatorio.",
      life: 3000,
    });
    return;
  }

  saving.value = true;
  try {
    const payload: TagInput = {
      color: form.color,
      name_es: form.name_es.trim(),
      name_en: normalizeOpt(form.name_en),
      name_jp: normalizeOpt(form.name_jp),
      name_romaji: normalizeOpt(form.name_romaji),
      aliases_text: normalizeOpt(form.aliases_text),
    };
    const savedTag = await core.saveTag(payload, props.editingTag?.id);
    initialSnapshot.value = JSON.stringify(form);
    toast.add({
      severity: "success",
      summary: isEditing.value ? "Tag actualizado" : "Tag creado",
      detail: payload.name_es,
      life: 2500,
    });
    emit("saved", savedTag);
    emit("update:visible", false);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando tag",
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
    :dismissable-mask="false"
    :close-on-escape="!isDirty"
    :header="isEditing ? 'Editar tag' : 'Nuevo tag global'"
    class="w-full max-w-lg"
    @update:visible="(val: boolean) => { if (!val) requestClose(); }"
  >
    <form class="flex flex-col gap-3.5" @submit.prevent="handleSubmit">
      <!-- Color Palette -->
      <div class="flex flex-col gap-1.5">
        <div class="flex items-center justify-between">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Color
          </label>
          <TagBadge
            :label="form.name_es.trim() || 'Vista previa'"
            :color="form.color"
            size="md"
          />
        </div>
        <div class="flex flex-wrap gap-2">
          <button
            v-for="item in TAG_COLORS"
            :key="item.value"
            type="button"
            :class="[
              'flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs transition-all',
              form.color === item.value
                ? 'border-primary-500 bg-primary-500/12 font-semibold text-primary-600 dark:text-primary-300'
                : 'border-surface-200 bg-surface-50 text-surface-600 hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300',
            ]"
            @click="form.color = item.value"
          >
            <span :class="['h-2.5 w-2.5 rounded-full', item.dotClass]" />
            <span>{{ item.label }}</span>
          </button>
        </div>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Nombre ES <span class="text-rose-500">*</span>
          </label>
          <InputText v-model="form.name_es" size="small" placeholder="Ej. Ciencia Ficción" autofocus />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Nombre EN
          </label>
          <InputText v-model="form.name_en" size="small" placeholder="Ej. Sci-Fi" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Nombre JP
          </label>
          <InputText v-model="form.name_jp" size="small" placeholder="Ej. サイエンスフィクション" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Romaji
          </label>
          <InputText v-model="form.name_romaji" size="small" placeholder="Ej. Saiensu Fikushon" />
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Alias extra (separados por coma)
        </label>
        <InputText
          v-model="form.aliases_text"
          size="small"
          placeholder="Ej. futurismo, cyberpunk, espacio"
        />
      </div>

      <div class="mt-2 flex justify-end gap-2">
        <Button
          type="button"
          size="small"
          severity="secondary"
          text
          label="Cancelar"
          @click="requestClose"
        />
        <Button
          type="submit"
          size="small"
          :label="isEditing ? 'Guardar cambios' : 'Crear tag'"
          :loading="saving"
        />
      </div>
    </form>
  </Dialog>
</template>
