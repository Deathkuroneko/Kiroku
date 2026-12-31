<script setup lang="ts">
import { computed } from "vue";
import Button from "primevue/button";
import Drawer from "primevue/drawer";
import InputNumber from "primevue/inputnumber";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import Textarea from "primevue/textarea";
import { Folder, Layers } from "@lucide/vue";

import type { MediaItemDto } from "@/types/media";
import CoverUploader from "@/shared/components/CoverUploader.vue";
import DynamicPairsEditor from "@/shared/components/DynamicPairsEditor.vue";
import FormDraftBanner from "@/shared/components/FormDraftBanner.vue";
import TagFieldSelector from "@/shared/components/tags/TagFieldSelector.vue";
import {
  useMediaForm,
  type MediaTargetOption,
} from "@/features/media/composables/useMediaForm";
import {
  MEDIA_STATUS_OPTIONS,
  MEDIA_SUBTYPE_OPTIONS,
} from "@/features/media/constants/mediaOptions";

const props = defineProps<{
  visible: boolean;
  editingItem: MediaItemDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const isEditing = computed(() => props.editingItem !== null);

const {
  saving,
  coverAttachment,
  activeUploadJobId,
  linkPairs,
  customPairs,
  form,
  targetOptions,
  isDirty,
  draftRestored,
  hasActiveDraft,
  clearDraft,
  requestClose,
  submit,
} = useMediaForm(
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

const selectedTargetOption = computed<MediaTargetOption | undefined>(() =>
  targetOptions.value.find((o) => o.value === form.target_key),
);
</script>

<template>
  <Drawer
    :visible="visible"
    position="right"
    :dismissable="false"
    :close-on-escape="!isDirty"
    :close-button-props="closeButtonProps"
    class="!w-full max-w-2xl"
    @update:visible="(val: boolean) => { if (!val) handleCloseRequest(); }"
  >
    <template #header>
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2 pr-2">
        <span class="text-base font-semibold text-surface-900 dark:text-surface-100">
          {{ isEditing ? "Editar ficha Media" : "Nueva ficha Media" }}
        </span>
        <FormDraftBanner
          :visible="!isEditing && hasActiveDraft"
          :restored="draftRestored"
          @clear="clearDraft"
        />
      </div>
    </template>
    <form class="flex flex-col gap-4 pb-6" @submit.prevent="submit">
      <!-- Target Location (Title or Collection) + Subtype -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Ubicación destino <span class="text-rose-500">*</span>
          </label>
          <Select
            v-model="form.target_key"
            :options="targetOptions"
            option-label="searchLabel"
            option-value="value"
            filter
            size="small"
            placeholder="Seleccionar biblioteca o colección..."
          >
            <template #value>
              <div v-if="selectedTargetOption" class="flex items-center gap-1.5 text-xs">
                <Layers v-if="selectedTargetOption.kind === 'title'" class="h-3.5 w-3.5 shrink-0 text-surface-500" />
                <Folder v-else class="h-3.5 w-3.5 shrink-0 text-surface-400" />
                <span class="truncate">{{ selectedTargetOption.searchLabel }}</span>
                <span
                  v-if="selectedTargetOption.kind === 'title'"
                  class="rounded bg-surface-200/80 px-1.5 py-0.5 text-[10px] text-surface-500 dark:bg-surface-800 dark:text-surface-400"
                >
                  directo
                </span>
              </div>
              <span v-else class="text-xs text-surface-400">Seleccionar ubicación...</span>
            </template>

            <template #option="{ option }">
              <div
                :class="[
                  'flex w-full items-center gap-1.5 text-xs',
                  option.kind === 'collection' ? 'pl-4' : 'font-semibold',
                ]"
              >
                <Layers v-if="option.kind === 'title'" class="h-3.5 w-3.5 shrink-0 text-surface-500" />
                <Folder v-else class="h-3.5 w-3.5 shrink-0 text-surface-400" />
                <span class="truncate">{{ option.label }}</span>
                <span
                  v-if="option.kind === 'title'"
                  class="ml-auto rounded bg-surface-200/70 px-1.5 py-0.5 text-[10px] font-normal text-surface-500 dark:bg-surface-800 dark:text-surface-400"
                >
                  directo
                </span>
              </div>
            </template>
          </Select>
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Subtipo de ficha
          </label>
          <Select
            v-model="form.subtype"
            :options="MEDIA_SUBTYPE_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
          />
        </div>
      </div>

      <!-- Cover -->
      <CoverUploader
        v-model="coverAttachment"
        v-model:active-job-id="activeUploadJobId"
        category="media"
        label="Portada Media"
      />

      <!-- Titles -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1 sm:col-span-2">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Título principal <span class="text-rose-500">*</span>
          </label>
          <InputText v-model="form.title" size="small" placeholder="Ej. Steins;Gate" autofocus />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Título EN</label>
          <InputText v-model="form.alt_title_en" size="small" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Título JP</label>
          <InputText v-model="form.alt_title_jp" size="small" />
        </div>
        <div class="flex flex-col gap-1 sm:col-span-2">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Romaji</label>
          <InputText v-model="form.alt_title_romaji" size="small" />
        </div>
      </div>

      <!-- Status & Year -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Estado</label>
          <Select
            v-model="form.status"
            :options="MEDIA_STATUS_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
          />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Año</label>
          <InputNumber v-model="form.release_year" size="small" :use-grouping="false" :min="1900" :max="2100" />
        </div>
      </div>

      <!-- Adaptive Subtype Metadata -->
      <section
        class="flex flex-col gap-3 rounded-xl border border-surface-200 bg-surface-50/70 p-3.5 dark:border-surface-800 dark:bg-surface-950/60"
      >
        <p class="text-xs font-semibold text-surface-700 dark:text-surface-200">
          Detalles específicos ({{ form.subtype === 'episodic' ? 'Episódico' : form.subtype === 'game' ? 'Juego' : 'General' }})
        </p>

        <div v-if="form.subtype === 'episodic'" class="grid grid-cols-1 gap-3 sm:grid-cols-3">
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Estudio / Autor</label>
            <InputText v-model="form.studio" size="small" placeholder="Ej. White Fox" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Temporadas</label>
            <InputNumber v-model="form.seasons" size="small" :min="0" :use-grouping="false" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Capítulos</label>
            <InputNumber v-model="form.episodes" size="small" :min="0" :use-grouping="false" />
          </div>
        </div>

        <div v-else-if="form.subtype === 'game'" class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Desarrollador</label>
            <InputText v-model="form.developer" size="small" placeholder="Ej. FromSoftware" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Plataforma</label>
            <InputText v-model="form.platform" size="small" placeholder="Ej. PC / Switch" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Horas jugadas</label>
            <InputNumber v-model="form.hours_played" size="small" :min="0" :max-fraction-digits="1" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs text-surface-500">Progreso</label>
            <InputText v-model="form.progress" size="small" placeholder="Ej. 100% / Capítulo 4" />
          </div>
        </div>

        <div v-else class="flex flex-col gap-1">
          <label class="text-xs text-surface-500">Autor / Estudio</label>
          <InputText v-model="form.author" size="small" placeholder="Autor, editorial o creador" />
        </div>
      </section>

      <!-- Multilingual Tags -->
      <TagFieldSelector v-model="form.tag_ids" />

      <!-- Synopsis & Notes -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Sinopsis</label>
          <Textarea v-model="form.synopsis" rows="3" auto-resize class="!text-xs" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Notas personales</label>
          <Textarea v-model="form.notes" rows="3" auto-resize class="!text-xs" />
        </div>
      </div>

      <DynamicPairsEditor
        v-model="linkPairs"
        title="Enlaces externos"
        first-placeholder="Etiqueta (ej. MAL)"
        second-placeholder="https://..."
        add-label="Enlace"
      />
      <DynamicPairsEditor
        v-model="customPairs"
        title="Campos personalizados"
        first-placeholder="Clave"
        second-placeholder="Valor"
        add-label="Campo"
      />
    </form>

    <template #footer>
      <div class="flex w-full justify-end gap-2 border-t border-surface-200 bg-surface-0 pt-3 dark:border-surface-800 dark:bg-surface-900">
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
          type="button"
          size="small"
          :label="isEditing ? 'Guardar cambios' : 'Crear ficha'"
          :loading="saving"
          @click="submit"
        />
      </div>
    </template>
  </Drawer>
</template>
