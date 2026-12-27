<script setup lang="ts">
import { computed, ref } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import {
  ChevronDown,
  ChevronRight,
  FileText,
  Folder,
  Inbox,
  Layers,
  MoreHorizontal,
  Plus,
  Star,
} from "@lucide/vue";

import type { NoteSubtopicDto, NoteTopicTreeDto } from "@/types/notes";
import { useNotesStore } from "@/stores/useNotesStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";

const emit = defineEmits<{
  createTopic: [];
  editTopic: [topic: NoteTopicTreeDto];
  createSubtopic: [topic: NoteTopicTreeDto];
  editSubtopic: [subtopic: NoteSubtopicDto];
  selectNote: [noteId: string];
}>();

const notes = useNotesStore();
const confirm = useConfirm();
const toast = useToast();

const collapsedTopics = ref<Set<string>>(new Set());
const topicsExpanded = ref(true);
const quickListExpanded = ref(true);
const topicMenuRef = ref<InstanceType<typeof Menu> | null>(null);
const subMenuRef = ref<InstanceType<typeof Menu> | null>(null);

const activeLocationSummary = computed(() => {
  if (notes.uncategorizedOnly || !notes.selectedTopicId) return null;
  const topic = notes.tree.topics.find((t) => t.id === notes.selectedTopicId);
  if (!topic) return null;
  if (notes.selectedSubtopicId) {
    const sub = topic.subtopics.find((s) => s.id === notes.selectedSubtopicId);
    if (sub) {
      return {
        color: topic.color,
        label: `${topic.name} › ${sub.name}`,
      };
    }
  }
  return {
    color: topic.color,
    label: topic.name,
  };
});

const activeEditorNote = computed(() =>
  notes.isEditorOpen && notes.activeNote ? notes.activeNote : null,
);

const activeTopic = ref<NoteTopicTreeDto | null>(null);
const activeSubtopic = ref<NoteSubtopicDto | null>(null);

const topicMenuItems = ref<MenuItem[]>([
  {
    label: "Nuevo subtema",
    command: () => {
      if (activeTopic.value) emit("createSubtopic", activeTopic.value);
    },
  },
  {
    label: "Editar tema",
    command: () => {
      if (activeTopic.value) emit("editTopic", activeTopic.value);
    },
  },
  {
    label: "Eliminar tema",
    class: "text-red-500",
    command: () => {
      if (activeTopic.value) confirmDeleteTopic(activeTopic.value);
    },
  },
]);

const subMenuItems = ref<MenuItem[]>([
  {
    label: "Editar subtema",
    command: () => {
      if (activeSubtopic.value) emit("editSubtopic", activeSubtopic.value);
    },
  },
  {
    label: "Eliminar subtema",
    class: "text-red-500",
    command: () => {
      if (activeSubtopic.value) confirmDeleteSubtopic(activeSubtopic.value);
    },
  },
]);

function toggleCollapse(topicId: string) {
  const next = new Set(collapsedTopics.value);
  if (next.has(topicId)) next.delete(topicId);
  else next.add(topicId);
  collapsedTopics.value = next;
}

function openTopicMenu(event: Event, topic: NoteTopicTreeDto) {
  event.stopPropagation();
  activeTopic.value = topic;
  topicMenuRef.value?.toggle(event);
}

function openSubMenu(event: Event, sub: NoteSubtopicDto) {
  event.stopPropagation();
  activeSubtopic.value = sub;
  subMenuRef.value?.toggle(event);
}

function confirmDeleteTopic(topic: NoteTopicTreeDto) {
  confirm.require({
    header: "Eliminar tema",
    message: `¿Enviar el tema "${topic.name}" y sus ${topic.total_count} nota(s) a la Papelera? Podrás restaurarlas más adelante.`,
    acceptLabel: "Enviar a papelera",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        const count = await notes.softDeleteTopic(topic.id);
        toast.add({
          severity: "info",
          summary: "Tema enviado a papelera",
          detail: `"${topic.name}" (${count} nota(s) en papelera).`,
          life: 3200,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando tema",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    },
  });
}

function confirmDeleteSubtopic(sub: NoteSubtopicDto) {
  confirm.require({
    header: "Eliminar subtema",
    message: `¿Enviar el subtema "${sub.name}" y sus ${sub.active_count} nota(s) a la Papelera?`,
    acceptLabel: "Enviar a papelera",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        const count = await notes.softDeleteSubtopic(sub.id);
        toast.add({
          severity: "info",
          summary: "Subtema enviado a papelera",
          detail: `"${sub.name}" (${count} nota(s) en papelera).`,
          life: 3200,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando subtema",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    },
  });
}

function isAllSelected(): boolean {
  return !notes.uncategorizedOnly && notes.selectedTopicId === null && notes.selectedSubtopicId === null;
}
</script>

<template>
  <aside
    class="flex w-full shrink-0 flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-0 p-3 lg:w-64 dark:border-surface-800 dark:bg-surface-900"
  >
    <Menu ref="topicMenuRef" :model="topicMenuItems" popup />
    <Menu ref="subMenuRef" :model="subMenuItems" popup />

    <!-- Fixed Top Entries -->
    <div class="flex flex-col gap-1">
      <button
        type="button"
        :class="[
          'flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-left text-xs font-medium transition-colors',
          isAllSelected()
            ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
            : 'text-surface-700 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
        ]"
        @click="notes.selectAll()"
      >
        <span class="flex min-w-0 items-center gap-2">
          <Layers class="h-3.5 w-3.5 shrink-0" />
          <span class="truncate">Todas las notas</span>
        </span>
        <span
          class="shrink-0 rounded-full bg-surface-100 px-2 py-0.5 text-[10px] font-semibold text-surface-600 dark:bg-surface-800 dark:text-surface-300"
        >
          {{ notes.tree.total_active }}
        </span>
      </button>

      <button
        type="button"
        :class="[
          'flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-left text-xs font-medium transition-colors',
          notes.uncategorizedOnly
            ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
            : 'text-surface-700 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
        ]"
        @click="notes.selectUncategorized()"
      >
        <span class="flex min-w-0 items-center gap-2">
          <Inbox class="h-3.5 w-3.5 shrink-0" />
          <span class="truncate">Sin tema</span>
        </span>
        <span
          class="shrink-0 rounded-full bg-surface-100 px-2 py-0.5 text-[10px] font-semibold text-surface-600 dark:bg-surface-800 dark:text-surface-300"
        >
          {{ notes.tree.uncategorized_count }}
        </span>
      </button>
    </div>

    <!-- 2-Level Topic / Subtopic Tree -->
    <div class="border-t border-surface-200 pt-2.5 dark:border-surface-800">
      <button
        type="button"
        class="mb-1 flex w-full cursor-pointer items-center justify-between px-2 py-0.5 text-[10px] font-semibold tracking-wider text-surface-400 uppercase hover:text-surface-600 dark:text-surface-500 dark:hover:text-surface-300"
        @click="topicsExpanded = !topicsExpanded"
      >
        <span>Temas ({{ notes.tree.topics.length }})</span>
        <ChevronDown v-if="topicsExpanded" class="h-3.5 w-3.5" />
        <ChevronRight v-else class="h-3.5 w-3.5" />
      </button>

      <!-- Active Location Guide when Collapsed -->
      <button
        v-if="!topicsExpanded && activeLocationSummary"
        type="button"
        class="mt-0.5 flex w-full cursor-pointer items-center gap-2 rounded-lg bg-primary-500/12 px-2 py-1.5 text-left text-xs font-medium text-primary-600 transition-colors hover:bg-primary-500/18 dark:bg-primary-400/15 dark:text-primary-300 dark:hover:bg-primary-400/20"
        :title="activeLocationSummary.label"
        @click="topicsExpanded = true"
      >
        <span
          v-if="activeLocationSummary.color"
          :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(activeLocationSummary.color).dotClass]"
        />
        <Folder v-else class="h-3.5 w-3.5 shrink-0 opacity-80" />
        <span class="min-w-0 flex-1 truncate">{{ activeLocationSummary.label }}</span>
      </button>

      <div v-if="topicsExpanded" class="max-h-60 overflow-y-auto pr-0.5">
        <p
          v-if="notes.tree.topics.length === 0"
          class="px-2 py-3 text-[11px] text-surface-400 dark:text-surface-500"
        >
          Sin temas todavía. Puedes crear notas sueltas o agruparlas por tema y subtema.
        </p>

        <ul v-else class="flex flex-col gap-1">
        <li v-for="topic in notes.tree.topics" :key="topic.id" class="flex flex-col gap-0.5">
          <div class="group flex items-center gap-0.5">
            <button
              v-if="topic.subtopics.length > 0"
              type="button"
              class="flex h-6 w-5 shrink-0 cursor-pointer items-center justify-center rounded text-surface-500 hover:bg-surface-100 dark:text-surface-400 dark:hover:bg-surface-800"
              aria-label="Colapsar o expandir tema"
              @click="toggleCollapse(topic.id)"
            >
              <ChevronRight v-if="collapsedTopics.has(topic.id)" class="h-3.5 w-3.5" />
              <ChevronDown v-else class="h-3.5 w-3.5" />
            </button>
            <span v-else class="w-5 shrink-0" />

            <button
              type="button"
              :class="[
                'flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-2 rounded-lg px-2 py-1.5 text-left text-xs font-medium transition-colors',
                !notes.uncategorizedOnly &&
                notes.selectedTopicId === topic.id &&
                notes.selectedSubtopicId === null
                  ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
                  : 'text-surface-700 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
              ]"
              @click="notes.selectTopic(topic.id, false)"
            >
              <span class="flex min-w-0 items-center gap-2">
                <span
                  v-if="topic.color"
                  :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(topic.color).dotClass]"
                />
                <Folder v-else class="h-3.5 w-3.5 shrink-0 text-surface-400" />
                <span class="truncate">{{ topic.name }}</span>
              </span>
              <span
                class="shrink-0 rounded-full bg-surface-100 px-1.5 py-0.5 text-[10px] font-semibold text-surface-600 dark:bg-surface-800 dark:text-surface-300"
              >
                {{ topic.total_count }}
              </span>
            </button>

            <button
              type="button"
              class="flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-surface-400 opacity-70 transition-colors hover:bg-surface-100 hover:text-surface-700 group-hover:opacity-100 dark:hover:bg-surface-800 dark:hover:text-surface-200"
              aria-label="Opciones de tema"
              @click="openTopicMenu($event, topic)"
            >
              <MoreHorizontal class="h-3.5 w-3.5" />
            </button>
          </div>

          <!-- Subtopics -->
          <ul
            v-if="topic.subtopics.length > 0 && !collapsedTopics.has(topic.id)"
            class="ml-3.5 flex flex-col gap-0.5 border-l border-surface-300/80 pl-2 dark:border-surface-700/90"
          >
            <li
              v-for="sub in topic.subtopics"
              :key="sub.id"
              class="group/sub flex items-center gap-0.5"
            >
              <button
                type="button"
                :class="[
                  'flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-2 rounded-lg px-2 py-1 text-left text-xs transition-colors',
                  notes.selectedSubtopicId === sub.id
                    ? 'bg-primary-500/12 font-semibold text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
                    : 'text-surface-600 hover:bg-surface-100 dark:text-surface-400 dark:hover:bg-surface-800',
                ]"
                @click="notes.selectSubtopic(topic.id, sub.id)"
              >
                <span class="flex min-w-0 items-center gap-1.5">
                  <FileText class="h-3 w-3 shrink-0 opacity-70" />
                  <span class="truncate">{{ sub.name }}</span>
                </span>
                <span
                  class="shrink-0 rounded-full bg-surface-100 px-1.5 py-0.5 text-[10px] font-semibold text-surface-500 dark:bg-surface-800 dark:text-surface-400"
                >
                  {{ sub.active_count }}
                </span>
              </button>

              <button
                type="button"
                class="flex h-6 w-6 shrink-0 cursor-pointer items-center justify-center rounded-md text-surface-400 opacity-60 transition-colors hover:bg-surface-100 hover:text-surface-700 group-hover/sub:opacity-100 dark:hover:bg-surface-800 dark:hover:text-surface-200"
                aria-label="Opciones de subtema"
                @click="openSubMenu($event, sub)"
              >
                <MoreHorizontal class="h-3.5 w-3.5" />
              </button>
            </li>
          </ul>
        </li>
      </ul>
      </div>
    </div>

    <!-- Quick Note Switcher (without leaving editor) -->
    <div class="border-t border-surface-200 pt-2.5 dark:border-surface-800">
      <button
        type="button"
        class="mb-1 flex w-full cursor-pointer items-center justify-between px-2 py-0.5 text-[10px] font-semibold tracking-wider text-surface-400 uppercase hover:text-surface-600 dark:text-surface-500 dark:hover:text-surface-300"
        @click="quickListExpanded = !quickListExpanded"
      >
        <span>Notas en esta vista ({{ notes.items.length }})</span>
        <ChevronDown v-if="quickListExpanded" class="h-3.5 w-3.5" />
        <ChevronRight v-else class="h-3.5 w-3.5" />
      </button>

      <!-- Active Note Guide when Collapsed -->
      <button
        v-if="!quickListExpanded && activeEditorNote"
        type="button"
        class="mt-0.5 flex w-full cursor-pointer items-center gap-1.5 rounded-lg bg-cyan-500/15 px-2 py-1.5 text-left text-xs font-semibold text-cyan-700 transition-colors hover:bg-cyan-500/20 dark:bg-cyan-400/15 dark:text-cyan-300 dark:hover:bg-cyan-400/20"
        :title="activeEditorNote.title"
        @click="quickListExpanded = true"
      >
        <FileText class="h-3 w-3 shrink-0 opacity-80" />
        <span class="min-w-0 flex-1 truncate">{{ activeEditorNote.title }}</span>
        <Star
          v-if="activeEditorNote.is_favorite"
          class="h-3 w-3 shrink-0 fill-amber-400 text-amber-500"
        />
      </button>

      <div v-if="quickListExpanded" class="max-h-56 overflow-y-auto">
        <p
          v-if="notes.items.length === 0"
          class="px-2 py-2 text-[11px] text-surface-400 dark:text-surface-500"
        >
          Sin notas en esta vista.
        </p>

        <ul v-else class="flex flex-col gap-0.5">
          <li v-for="item in notes.items" :key="item.id">
            <button
              type="button"
              :class="[
                'flex w-full cursor-pointer items-center gap-1.5 rounded-lg px-2 py-1.5 text-left text-xs transition-colors',
                notes.isEditorOpen && notes.activeNote?.id === item.id
                  ? 'bg-cyan-500/15 font-semibold text-cyan-700 dark:bg-cyan-400/15 dark:text-cyan-300'
                  : 'text-surface-600 hover:bg-surface-100 hover:text-surface-900 dark:text-surface-300 dark:hover:bg-surface-800 dark:hover:text-surface-100',
              ]"
              :title="item.title"
              @click="emit('selectNote', item.id)"
            >
              <FileText class="h-3 w-3 shrink-0 opacity-70" />
              <span class="min-w-0 flex-1 truncate">{{ item.title }}</span>
              <Star
                v-if="item.is_favorite"
                class="h-3 w-3 shrink-0 fill-amber-400 text-amber-500"
              />
            </button>
          </li>
        </ul>
      </div>
    </div>

    <div class="mt-auto border-t border-surface-200 pt-2.5 dark:border-surface-800">
      <Button
        size="small"
        severity="secondary"
        outlined
        fluid
        label="Nuevo tema"
        @click="emit('createTopic')"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>
  </aside>
</template>
