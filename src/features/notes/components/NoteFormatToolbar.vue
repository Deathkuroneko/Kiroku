<script setup lang="ts">
import { computed, ref } from "vue";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import {
  Archive,
  Bold,
  CheckSquare,
  Code,
  Copy,
  Download,
  FileCode,
  FileText,
  Heading1,
  Heading2,
  ImagePlus,
  Italic,
  List,
  ListOrdered,
  Printer,
} from "@lucide/vue";

import type { MarkdownFormatAction } from "@/features/notes/utils/markdownEditor";
import type { NoteExportFormat } from "@/features/notes/utils/noteExport";

export type NoteEditorViewMode = "edit" | "split" | "preview";

const props = defineProps<{
  viewMode: NoteEditorViewMode;
  uploadingImage: boolean;
  canExport: boolean;
  canExportZip: boolean;
  canPrint: boolean;
}>();

const emit = defineEmits<{
  format: [action: MarkdownFormatAction];
  insertImage: [];
  "update:viewMode": [mode: NoteEditorViewMode];
  copyText: [];
  exportNote: [format: NoteExportFormat];
  printNote: [];
}>();

const downloadMenuRef = ref<InstanceType<typeof Menu> | null>(null);

const exportMenuItems = computed<MenuItem[]>(() => {
  const items: MenuItem[] = [
    {
      label: "Texto plano (.txt)",
      lucideIcon: FileText,
      disabled: !props.canExport,
      command: () => emit("exportNote", "txt"),
    },
    {
      label: "Markdown (.md)",
      lucideIcon: FileCode,
      disabled: !props.canExport,
      command: () => emit("exportNote", "md"),
    },
  ];
  if (props.canExportZip) {
    items.push({
      label: "Con imágenes (.zip)",
      lucideIcon: Archive,
      command: () => emit("exportNote", "zip"),
    });
  }
  items.push(
    { separator: true },
    {
      label: "Imprimir / Guardar como PDF",
      lucideIcon: Printer,
      disabled: !props.canPrint,
      command: () => emit("printNote"),
    },
  );
  return items;
});

const formatButtons: {
  action: MarkdownFormatAction;
  title: string;
  icon: typeof Bold;
}[] = [
  { action: "h1", title: "Encabezado 1 (#)", icon: Heading1 },
  { action: "h2", title: "Encabezado 2 (##)", icon: Heading2 },
  { action: "bold", title: "Negrita (**texto**)", icon: Bold },
  { action: "italic", title: "Cursiva (*texto*)", icon: Italic },
  { action: "ul", title: "Lista con viñetas (- )", icon: List },
  { action: "ol", title: "Lista numerada (1. )", icon: ListOrdered },
  { action: "checklist", title: "Lista de tareas (- [ ] )", icon: CheckSquare },
  { action: "code", title: "Bloque de código (```)", icon: Code },
];

const viewModes: { value: NoteEditorViewMode; label: string }[] = [
  { value: "edit", label: "Editar" },
  { value: "split", label: "Dividido" },
  { value: "preview", label: "Vista previa" },
];
</script>

<template>
  <div
    class="flex flex-wrap items-center justify-between gap-2 border-y border-surface-200 bg-surface-50/80 px-3 py-1.5 dark:border-surface-800 dark:bg-surface-950/60"
  >
    <!-- Format & Image Insertion Buttons -->
    <div class="flex flex-wrap items-center gap-1">
      <button
        v-for="btn in formatButtons"
        :key="btn.action"
        type="button"
        :title="btn.title"
        :aria-label="btn.title"
        :disabled="viewMode === 'preview'"
        class="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-transparent text-surface-700 transition-colors hover:border-surface-300 hover:bg-surface-200/80 disabled:cursor-not-allowed disabled:opacity-40 dark:text-surface-200 dark:hover:border-surface-700 dark:hover:bg-surface-800"
        @click="emit('format', btn.action)"
      >
        <component :is="btn.icon" class="h-3.5 w-3.5" :stroke-width="2" />
      </button>

      <span class="mx-1 h-4 w-px bg-surface-300 dark:bg-surface-700" />

      <button
        type="button"
        title="Insertar imagen desde disco (AVIF)"
        aria-label="Insertar imagen"
        :disabled="uploadingImage"
        class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-surface-300/80 bg-surface-0 px-2 text-[11px] font-medium text-surface-700 transition-colors hover:bg-surface-100 disabled:opacity-50 dark:border-surface-700 dark:bg-surface-900 dark:text-surface-200 dark:hover:bg-surface-800"
        @click="emit('insertImage')"
      >
        <ImagePlus class="h-3.5 w-3.5 shrink-0 text-cyan-600 dark:text-cyan-400" :stroke-width="2" />
        <span>{{ uploadingImage ? "Procesando..." : "Imagen" }}</span>
      </button>
    </div>

    <!-- View Mode Switcher + Copy -->
    <div class="flex flex-wrap items-center gap-2">
      <div
        class="inline-flex rounded-lg border border-surface-200 bg-surface-100/90 p-0.5 dark:border-surface-800 dark:bg-surface-900"
      >
        <button
          v-for="opt in viewModes"
          :key="opt.value"
          type="button"
          :class="[
            'cursor-pointer rounded-md px-2.5 py-1 text-[11px] font-medium transition-all',
            viewMode === opt.value
              ? 'bg-surface-0 text-primary-600 shadow-xs dark:bg-surface-800 dark:text-primary-300'
              : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
          ]"
          @click="emit('update:viewMode', opt.value)"
        >
          {{ opt.label }}
        </button>
      </div>

      <button
        type="button"
        title="Copiar contenido completo al portapapeles"
        class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-surface-300/80 bg-surface-0 px-2 text-[11px] font-medium text-surface-700 transition-colors hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-900 dark:text-surface-200 dark:hover:bg-surface-800"
        @click="emit('copyText')"
      >
        <Copy class="h-3.5 w-3.5 shrink-0" :stroke-width="2" />
        <span>Copiar texto</span>
      </button>

      <Menu ref="downloadMenuRef" :model="exportMenuItems" popup>
        <template #item="{ item, props: itemProps }">
          <a v-bind="itemProps.action" class="flex items-center gap-2 text-xs">
            <component :is="item.lucideIcon" v-if="item.lucideIcon" class="h-3.5 w-3.5 shrink-0" />
            <span>{{ item.label }}</span>
          </a>
        </template>
      </Menu>
      <button
        type="button"
        :disabled="!canExport && !canPrint"
        :title="canExport || canPrint ? 'Descargar o imprimir nota (.txt, .md, .zip, PDF)' : 'Escribe contenido para imprimir o guarda la nota para descargar'"
        class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-surface-300/80 bg-surface-0 px-2 text-[11px] font-medium text-surface-700 transition-colors hover:bg-surface-100 disabled:cursor-not-allowed disabled:opacity-45 dark:border-surface-700 dark:bg-surface-900 dark:text-surface-200 dark:hover:bg-surface-800"
        @click="(e: Event) => downloadMenuRef?.toggle(e)"
      >
        <Download class="h-3.5 w-3.5 shrink-0" :stroke-width="2" />
        <span>Descargar</span>
      </button>
    </div>
  </div>
</template>
