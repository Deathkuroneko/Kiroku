<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import Select from "primevue/select";

import type { NoteSubtopicDto, NoteTopicTreeDto } from "@/types/notes";
import { useNotesStore } from "@/stores/useNotesStore";
import { TAG_COLORS } from "@/shared/constants/tagColors";

const props = defineProps<{
  visible: boolean;
  mode: "topic" | "subtopic";
  editingTopic: NoteTopicTreeDto | null;
  editingSubtopic: NoteSubtopicDto | null;
  parentTopicId: string | null;
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
}>();

const notes = useNotesStore();
const toast = useToast();

const name = ref("");
const color = ref<string | null>(null);
const topicId = ref<string | null>(null);
const saving = ref(false);

const dialogHeader = computed(() => {
  if (props.mode === "topic") {
    return props.editingTopic ? "Editar tema" : "Nuevo tema de notas";
  }
  return props.editingSubtopic ? "Editar subtema" : "Nuevo subtema";
});

const topicOptions = computed(() =>
  notes.tree.topics.map((t) => ({ id: t.id, name: t.name })),
);

watch(
  () => props.visible,
  (open) => {
    if (!open) return;
    if (props.mode === "topic") {
      name.value = props.editingTopic?.name ?? "";
      color.value = props.editingTopic?.color ?? null;
      topicId.value = null;
    } else {
      name.value = props.editingSubtopic?.name ?? "";
      color.value = null;
      topicId.value =
        props.editingSubtopic?.topic_id ??
        props.parentTopicId ??
        notes.tree.topics[0]?.id ??
        null;
    }
  },
);

async function handleSubmit() {
  const trimmed = name.value.trim();
  if (!trimmed) {
    toast.add({
      severity: "warn",
      summary: "Nombre requerido",
      detail: "Escribe un nombre antes de guardar.",
      life: 2500,
    });
    return;
  }

  saving.value = true;
  try {
    if (props.mode === "topic") {
      await notes.saveTopic({
        id: props.editingTopic?.id ?? null,
        name: trimmed,
        color: color.value,
      });
      toast.add({
        severity: "success",
        summary: props.editingTopic ? "Tema actualizado" : "Tema creado",
        detail: trimmed,
        life: 2500,
      });
    } else {
      if (!topicId.value) {
        toast.add({
          severity: "warn",
          summary: "Tema padre requerido",
          detail: "Selecciona el tema al que pertenece el subtema.",
          life: 2500,
        });
        return;
      }
      await notes.saveSubtopic({
        id: props.editingSubtopic?.id ?? null,
        topic_id: topicId.value,
        name: trimmed,
      });
      toast.add({
        severity: "success",
        summary: props.editingSubtopic ? "Subtema actualizado" : "Subtema creado",
        detail: trimmed,
        life: 2500,
      });
    }
    emit("update:visible", false);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando",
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
      <div v-if="mode === 'subtopic'" class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Tema padre *
        </label>
        <Select
          v-model="topicId"
          :options="topicOptions"
          option-label="name"
          option-value="id"
          size="small"
          empty-message="No hay temas creados"
          class="w-full"
        />
      </div>

      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Nombre *
        </label>
        <InputText
          v-model="name"
          size="small"
          autofocus
          :placeholder="
            mode === 'topic'
              ? 'Ej: Trabajo, Estudio, Ideas, Personal...'
              : 'Ej: Reuniones, Guías, Apuntes...'
          "
          class="w-full"
        />
      </div>

      <div v-if="mode === 'topic'" class="flex flex-col gap-2">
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
          :label="editingTopic || editingSubtopic ? 'Guardar cambios' : 'Crear'"
          :loading="saving"
        />
      </div>
    </form>
  </Dialog>
</template>
