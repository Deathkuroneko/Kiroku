<script setup lang="ts">
import { computed } from "vue";
import Button from "primevue/button";
import Checkbox from "primevue/checkbox";
import Drawer from "primevue/drawer";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import Textarea from "primevue/textarea";
import { AlertTriangle, Eye, Save } from "@lucide/vue";

import type { LinkDuplicateMatchDto, LinkItemDto } from "@/types/links";
import FormDraftBanner from "@/shared/components/FormDraftBanner.vue";
import TagFieldSelector from "@/shared/components/tags/TagFieldSelector.vue";
import {
  CUSTOM_LINK_KIND_VALUE,
  useLinkForm,
} from "@/features/links/composables/useLinkForm";

const props = defineProps<{
  visible: boolean;
  editingItem: LinkItemDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
  viewExisting: [match: LinkDuplicateMatchDto];
}>();

const isEditing = computed(() => props.editingItem !== null);

const {
  form,
  duplicates,
  saving,
  folderOptions,
  kindOptions,
  isDirty,
  draftRestored,
  hasActiveDraft,
  clearDraft,
  requestClose,
  submit,
} = useLinkForm(
  () => props.visible,
  () => props.editingItem,
  () => emit("update:visible", false),
);

const closeButtonProps = computed(() =>
  !isEditing.value && hasActiveDraft.value
    ? {
        severity: "secondary",
        text: true,
        rounded: true,
        title: "Cerrar temporalmente (el borrador se conserva)",
      }
    : undefined,
);

function handleCloseRequest() {
  requestClose(() => emit("update:visible", false));
}

function handleKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    event.preventDefault();
    void submit();
  }
}
</script>

<template>
  <Drawer
    :visible="visible"
    position="right"
    :dismissable="false"
    :close-on-escape="!isDirty"
    :close-button-props="closeButtonProps"
    class="!w-full max-w-xl"
    @update:visible="(val: boolean) => { if (!val) handleCloseRequest(); }"
  >
    <template #header>
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2 pr-2">
        <span class="text-base font-semibold text-surface-900 dark:text-surface-100">
          {{ isEditing ? "Editar recurso" : "Nuevo recurso" }}
        </span>
        <FormDraftBanner
          :visible="!isEditing && hasActiveDraft"
          :restored="draftRestored"
          @clear="clearDraft"
        />
      </div>
    </template>

    <form class="flex flex-col gap-3.5" @submit.prevent="submit" @keydown="handleKeydown">
      <!-- URL + Live Duplicate Detection -->
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          URL *
        </label>
        <InputText
          v-model="form.url"
          size="small"
          autofocus
          placeholder="https://github.com/... o dominio directo"
          class="w-full font-mono !text-xs"
        />

        <!-- Duplicate Alert Card (non-blocking) -->
        <div
          v-if="duplicates.length > 0"
          class="flex flex-col gap-2 rounded-xl border border-amber-500/40 bg-amber-500/10 p-3 text-xs text-amber-900 dark:border-amber-400/35 dark:bg-amber-500/12 dark:text-amber-200"
        >
          <div class="flex items-center gap-1.5 font-semibold">
            <AlertTriangle class="h-4 w-4 shrink-0 text-amber-500" />
            Esta URL ya está guardada ({{ duplicates.length }})
          </div>

          <div
            v-for="dup in duplicates"
            :key="dup.id"
            class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-500/25 bg-surface-0/80 px-2.5 py-1.5 dark:bg-surface-900/70"
          >
            <div class="min-w-0 flex-1">
              <p class="truncate font-semibold text-surface-900 dark:text-surface-100">
                {{ dup.title }}
              </p>
              <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
                {{ dup.folder_name || "Sin carpeta" }} · {{ dup.kind }}
                <span
                  v-if="dup.is_in_trash"
                  class="ml-1 rounded-full bg-rose-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-rose-700 dark:text-rose-300"
                >
                  En papelera
                </span>
              </p>
            </div>

            <Button
              type="button"
              size="small"
              severity="warn"
              outlined
              label="Ver existente"
              @click="emit('viewExisting', dup)"
            >
              <template #icon>
                <Eye class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
          </div>
        </div>
      </div>

      <!-- Title -->
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Título *
        </label>
        <InputText
          v-model="form.title"
          size="small"
          placeholder="Nombre claro del recurso o herramienta"
          class="w-full"
        />
      </div>

      <!-- Folder + Kind -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
            Carpeta
          </label>
          <Select
            v-model="form.folderId"
            :options="folderOptions"
            option-label="name"
            option-value="id"
            size="small"
            class="w-full"
          />
        </div>

        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
            Tipo
          </label>
          <Select
            v-model="form.selectedKind"
            :options="kindOptions"
            option-label="label"
            option-value="value"
            size="small"
            class="w-full"
          />
        </div>
      </div>

      <!-- Custom Kind Input -->
      <div v-if="form.selectedKind === CUSTOM_LINK_KIND_VALUE" class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Nombre del nuevo tipo personalizado
        </label>
        <InputText
          v-model="form.customKind"
          size="small"
          placeholder="Ej: Prompts, Dataset, Plantilla, Podcast..."
          class="w-full"
        />
      </div>

      <!-- Quick Note -->
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Nota rápida
        </label>
        <Textarea
          v-model="form.notes"
          rows="3"
          auto-resize
          placeholder="Para qué sirve, credenciales públicas, versión recomendada..."
          class="w-full !text-xs"
        />
      </div>

      <!-- Global Tags -->
      <TagFieldSelector v-model="form.tagIds" label="Tags globales" />

      <!-- Favorite -->
      <label class="flex cursor-pointer items-center gap-2 pt-1 text-xs font-medium text-surface-700 dark:text-surface-200">
        <Checkbox v-model="form.isFavorite" binary input-id="link-favorite-checkbox" />
        <span>Marcar como favorito</span>
      </label>

      <!-- Footer Buttons -->
      <div class="mt-2 flex items-center justify-between gap-2 border-t border-surface-200 pt-3 dark:border-surface-800">
        <span class="text-[11px] text-surface-400">
          Atajo: <kbd class="rounded border border-surface-300 px-1 py-0.5 font-mono text-[10px] dark:border-surface-700">Ctrl+Enter</kbd>
        </span>

        <div class="flex items-center gap-2">
          <Button
            v-tooltip.top="!isEditing && hasActiveDraft ? 'Cierra temporalmente el panel conservando el borrador' : undefined"
            type="button"
            size="small"
            severity="secondary"
            text
            :label="!isEditing && hasActiveDraft ? 'Ocultar (borrador)' : 'Cancelar'"
            @click="handleCloseRequest"
          />
          <Button
            type="submit"
            size="small"
            :label="isEditing ? 'Guardar cambios' : 'Guardar recurso'"
            :loading="saving"
          >
            <template #icon>
              <Save class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>
    </form>
  </Drawer>
</template>
