<script setup lang="ts">
import { computed, ref, watch } from "vue";
import Button from "primevue/button";
import Checkbox from "primevue/checkbox";
import Drawer from "primevue/drawer";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import Textarea from "primevue/textarea";
import {
  ArrowDown,
  ArrowUp,
  Bookmark,
  ChevronDown,
  ChevronRight,
  Code2,
  CornerDownRight,
  FileText,
  Folder,
  Image as ImageIcon,
  Plus,
  Sparkles,
  Star,
  Trash2,
} from "@lucide/vue";

import type { TechSnippetDto } from "@/types/tech";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import CoverUploader from "@/shared/components/CoverUploader.vue";
import FormDraftBanner from "@/shared/components/FormDraftBanner.vue";
import {
  useTechSnippetForm,
  type EditableBlock,
  type TechTargetOption,
} from "@/features/tech/composables/useTechSnippetForm";
import { COMMON_CODE_LANGUAGES } from "@/features/tech/utils/highlightCode";

const props = defineProps<{
  visible: boolean;
  editingSnippet: TechSnippetDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const isEditing = computed(() => props.editingSnippet !== null);
const showInfoCover = ref(false);

const {
  saving,
  editorMode,
  coverAttachment,
  activeUploadJobId,
  blocks,
  form,
  comfy,
  targetOptions,
  isDirty,
  draftRestored,
  hasActiveDraft,
  clearDraft,
  requestClose,
  setEditorMode,
  addBlock,
  addPromptTemplate,
  moveBlock,
  removeBlock,
  submit,
} = useTechSnippetForm(
  () => props.visible,
  () => props.editingSnippet,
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

const selectedTargetOption = computed<TechTargetOption | undefined>(() =>
  targetOptions.value.find((o) => o.value === form.target_key),
);

watch(
  () => [props.visible, coverAttachment.value] as const,
  ([open, att]) => {
    if (open) showInfoCover.value = Boolean(att);
  },
  { immediate: true },
);

function handleEditorKeydown(event: KeyboardEvent, block?: EditableBlock) {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    event.preventDefault();
    void submit();
    return;
  }

  if (block && event.key === "Tab") {
    event.preventDefault();
    const target = event.target as HTMLTextAreaElement;
    const start = target.selectionStart;
    const end = target.selectionEnd;
    block.content = `${block.content.slice(0, start)}  ${block.content.slice(end)}`;
    requestAnimationFrame(() => {
      target.selectionStart = target.selectionEnd = start + 2;
    });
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
    class="!w-full max-w-3xl"
    @update:visible="(val: boolean) => { if (!val) handleCloseRequest(); }"
  >
    <template #header>
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2 pr-2">
        <span class="text-base font-semibold text-surface-900 dark:text-surface-100">
          {{ isEditing ? "Editar Snippet Técnico" : "Nuevo Snippet Técnico" }}
        </span>
        <FormDraftBanner
          :visible="!isEditing && hasActiveDraft"
          :restored="draftRestored"
          @clear="clearDraft"
        />
      </div>
    </template>
    <form
      id="tech-snippet-form"
      class="flex flex-col gap-4 pb-2"
      @submit.prevent="submit"
      @keydown="(e) => handleEditorKeydown(e)"
    >
      <!-- Visual Mode Selector (UI-only) -->
      <div class="grid grid-cols-2 gap-1.5 rounded-xl border border-surface-200 bg-surface-100/80 p-1 dark:border-surface-800 dark:bg-surface-950/70">
        <button
          type="button"
          :class="[
            'flex cursor-pointer items-center justify-center gap-2 rounded-lg px-3 py-1.5 text-xs font-semibold transition-all',
            editorMode === 'info'
              ? 'bg-surface-0 text-surface-900 shadow-xs dark:bg-surface-800 dark:text-surface-100'
              : 'text-surface-500 hover:text-surface-800 dark:text-surface-400 dark:hover:text-surface-200',
          ]"
          @click="setEditorMode('info')"
        >
          <Code2 class="h-3.5 w-3.5 shrink-0" />
          <span>Info / Código</span>
        </button>

        <button
          type="button"
          :class="[
            'flex cursor-pointer items-center justify-center gap-2 rounded-lg px-3 py-1.5 text-xs font-semibold transition-all',
            editorMode === 'comfy'
              ? 'bg-surface-0 text-violet-700 shadow-xs dark:bg-surface-800 dark:text-violet-300'
              : 'text-surface-500 hover:text-surface-800 dark:text-surface-400 dark:hover:text-surface-200',
          ]"
          @click="setEditorMode('comfy')"
        >
          <ImageIcon class="h-3.5 w-3.5 shrink-0" />
          <span>Imagen / ComfyUI</span>
        </button>
      </div>

      <!-- Flexible Target Location & Favorite -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_auto]">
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
            placeholder="Seleccionar espacio, sección o tema..."
          >
            <template #value>
              <div v-if="selectedTargetOption" class="flex items-center gap-1.5 text-xs">
                <Folder v-if="selectedTargetOption.kind === 'title'" class="h-3.5 w-3.5 shrink-0 text-surface-500" />
                <span
                  v-else-if="selectedTargetOption.kind === 'category'"
                  :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(selectedTargetOption.color).dotClass]"
                />
                <Bookmark
                  v-else-if="selectedTargetOption.isPrimary"
                  class="h-3.5 w-3.5 shrink-0 text-indigo-500 dark:text-indigo-400"
                />
                <CornerDownRight v-else class="h-3.5 w-3.5 shrink-0 text-sky-400" />
                <span class="truncate">{{ selectedTargetOption.searchLabel }}</span>
                <span
                  v-if="selectedTargetOption.kind !== 'subtitle'"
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
                  option.kind === 'category' ? 'pl-4' : option.kind === 'subtitle' ? 'pl-8' : 'font-semibold',
                ]"
              >
                <Folder v-if="option.kind === 'title'" class="h-3.5 w-3.5 shrink-0 text-surface-500" />
                <span
                  v-else-if="option.kind === 'category'"
                  :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(option.color).dotClass]"
                />
                <Bookmark
                  v-else-if="option.isPrimary"
                  class="h-3.5 w-3.5 shrink-0 text-indigo-500 dark:text-indigo-400"
                />
                <CornerDownRight v-else class="h-3.5 w-3.5 shrink-0 text-sky-400" />
                <span class="truncate">{{ option.label }}</span>
                <span
                  v-if="option.kind !== 'subtitle'"
                  class="ml-auto rounded bg-surface-200/70 px-1.5 py-0.5 text-[10px] font-normal text-surface-500 dark:bg-surface-800 dark:text-surface-400"
                >
                  directo
                </span>
              </div>
            </template>
          </Select>
        </div>

        <label class="mt-5 flex cursor-pointer items-center gap-2 text-xs font-medium text-surface-700 dark:text-surface-200">
          <Checkbox v-model="form.is_favorite" binary input-id="tech-fav-chk" />
          <Star :class="['h-4 w-4', form.is_favorite ? 'fill-amber-400 text-amber-400' : 'text-surface-400']" />
          <span>Favorito</span>
        </label>
      </div>

      <!-- Title -->
      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Título <span class="text-rose-500">*</span>
        </label>
        <InputText
          v-model="form.title"
          size="small"
          :placeholder="editorMode === 'comfy' ? 'Ej. Retrato Anime Flux / LoRA' : 'Ej. Configurar SQLite WAL en SQLx'"
          autofocus
        />
      </div>

      <!-- ComfyUI Mode -->
      <template v-if="editorMode === 'comfy'">
        <CoverUploader
          v-model="coverAttachment"
          v-model:active-job-id="activeUploadJobId"
          category="tech"
          label="Imagen generada / referencia (opcional)"
        />

        <section class="flex flex-col gap-2.5 rounded-xl border border-violet-500/20 bg-violet-500/5 p-3 dark:border-violet-500/25 dark:bg-violet-500/10">
          <div class="flex items-center gap-1.5 text-xs font-semibold text-violet-700 dark:text-violet-300">
            <Sparkles class="h-3.5 w-3.5 shrink-0" />
            <span>Parámetros de generación (opcionales)</span>
          </div>

          <div class="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
            <div class="flex flex-col gap-1">
              <label class="text-[11px] font-medium text-surface-600 dark:text-surface-300">Pasos</label>
              <InputText v-model="comfy.steps" size="small" placeholder="29" class="!text-xs" />
            </div>
            <div class="flex flex-col gap-1">
              <label class="text-[11px] font-medium text-surface-600 dark:text-surface-300">CFG</label>
              <InputText v-model="comfy.cfg" size="small" placeholder="5.5" class="!text-xs" />
            </div>
            <div class="flex flex-col gap-1">
              <label class="text-[11px] font-medium text-surface-600 dark:text-surface-300">Muestreador</label>
              <InputText v-model="comfy.sampler" size="small" placeholder="euler_a" class="!text-xs" />
            </div>
            <div class="flex flex-col gap-1">
              <label class="text-[11px] font-medium text-surface-600 dark:text-surface-300">Scheduler</label>
              <InputText v-model="comfy.scheduler" size="small" placeholder="normal" class="!text-xs" />
            </div>
          </div>

          <div class="flex flex-col gap-1">
            <label class="text-[11px] font-medium text-surface-600 dark:text-surface-300">
              Nota breve o URL (opcional)
            </label>
            <InputText
              v-model="comfy.extraText"
              size="small"
              placeholder="Ej. https://civitai.com/models/... o checkpoint usado"
              class="!text-xs"
            />
          </div>
        </section>
      </template>

      <!-- Info / Code Mode -->
      <template v-else>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Descripción breve</label>
          <Textarea v-model="form.description" rows="2" auto-resize placeholder="Contexto, enlaces o notas rápidas..." class="!text-xs" />
        </div>

        <div class="rounded-xl border border-surface-200 bg-surface-50/60 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/50">
          <button
            type="button"
            class="flex w-full cursor-pointer items-center justify-between text-xs font-medium text-surface-600 hover:text-surface-900 dark:text-surface-300 dark:hover:text-surface-100"
            @click="showInfoCover = !showInfoCover"
          >
            <span class="flex items-center gap-1.5">
              <ImageIcon class="h-3.5 w-3.5 text-surface-400" />
              <span>Imagen de referencia (opcional)</span>
            </span>
            <ChevronDown v-if="showInfoCover" class="h-4 w-4 text-surface-400" />
            <ChevronRight v-else class="h-4 w-4 text-surface-400" />
          </button>

          <div v-if="showInfoCover" class="mt-2.5">
            <CoverUploader
              v-model="coverAttachment"
              v-model:active-job-id="activeUploadJobId"
              category="tech"
              label="Adjuntar imagen AVIF"
            />
          </div>
        </div>
      </template>

      <!-- Multi-Block Editor -->
      <section class="flex flex-col gap-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-xs font-semibold text-surface-700 dark:text-surface-200">
            Bloques ({{ blocks.length }}) · <span class="font-normal text-surface-400">Tab = 2 espacios · Ctrl+Enter guarda</span>
          </span>
          <div class="flex flex-wrap items-center gap-1.5">
            <Button
              v-if="editorMode === 'comfy'"
              type="button"
              size="small"
              severity="help"
              outlined
              label="Plantilla Positivo / Negativo"
              @click="addPromptTemplate"
            >
              <template #icon>
                <Plus class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
            <Button type="button" size="small" severity="secondary" outlined label="Bloque de Código" @click="addBlock('code')">
              <template #icon>
                <Code2 class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
            <Button type="button" size="small" severity="secondary" outlined label="Bloque de Texto" @click="addBlock('text')">
              <template #icon>
                <FileText class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
          </div>
        </div>

        <div
          v-for="(block, idx) in blocks"
          :key="block.localKey"
          class="flex flex-col gap-2 rounded-xl border border-surface-200 bg-surface-50/70 p-3 dark:border-surface-800 dark:bg-surface-950/60"
        >
          <div class="flex flex-wrap items-center gap-2">
            <span
              :class="[
                'inline-flex items-center gap-1 rounded-md px-2 py-0.5 text-[10px] font-semibold uppercase',
                block.block_type === 'code'
                  ? 'bg-sky-500/15 text-sky-600 dark:text-sky-300'
                  : 'bg-amber-500/15 text-amber-700 dark:text-amber-300',
              ]"
            >
              <Code2 v-if="block.block_type === 'code'" class="h-3 w-3" />
              <FileText v-else class="h-3 w-3" />
              {{ block.block_type === "code" ? "Código" : "Texto" }}
            </span>

            <InputText v-model="block.title" size="small" placeholder="Título del bloque (opcional)" class="min-w-40 flex-1 !text-xs" />

            <Select
              v-if="block.block_type === 'code'"
              v-model="block.language"
              :options="COMMON_CODE_LANGUAGES"
              editable
              size="small"
              placeholder="Lenguaje"
              class="!w-36"
            />

            <div class="flex items-center gap-0.5">
              <Button type="button" text rounded size="small" severity="secondary" :disabled="idx === 0" @click="moveBlock(idx, -1)">
                <template #icon><ArrowUp class="h-3.5 w-3.5" /></template>
              </Button>
              <Button type="button" text rounded size="small" severity="secondary" :disabled="idx === blocks.length - 1" @click="moveBlock(idx, 1)">
                <template #icon><ArrowDown class="h-3.5 w-3.5" /></template>
              </Button>
              <Button type="button" text rounded size="small" severity="danger" @click="removeBlock(idx)">
                <template #icon><Trash2 class="h-3.5 w-3.5" /></template>
              </Button>
            </div>
          </div>

          <textarea
            v-model="block.content"
            :rows="block.block_type === 'code' ? 6 : 3"
            :placeholder="block.block_type === 'code' ? 'Escribe o pega código aquí...' : 'Escribe notas, prompt o explicación...'"
            :class="[
              'w-full resize-y rounded-lg border p-2.5 text-xs outline-none focus:border-primary-500',
              block.block_type === 'code'
                ? 'border-slate-700 bg-[#1c2128] font-mono leading-5 text-slate-100 placeholder:text-slate-500'
                : 'border-surface-300 bg-surface-0 text-surface-800 dark:border-surface-700 dark:bg-surface-900 dark:text-surface-100',
            ]"
            @keydown.stop="(e) => handleEditorKeydown(e, block)"
          />
        </div>
      </section>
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
        <Button type="submit" form="tech-snippet-form" size="small" :label="isEditing ? 'Guardar cambios' : 'Crear snippet'" :loading="saving" />
      </div>
    </template>
  </Drawer>
</template>
