<script setup lang="ts">
import { computed } from "vue";
import { isTauriRuntime, openExternalUrl } from "@/api";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { renderNoteMarkdown } from "@/features/notes/utils/markdownRender";

const props = defineProps<{
  content: string;
}>();

const emit = defineEmits<{
  toggleChecklist: [index: number];
  openImage: [payload: { src: string; alt: string }];
}>();

const { resolveAssetUrl, assetBaseDir } = useAssetUrl();

const renderedHtml = computed(() => {
  // Depend reactively on assetBaseDir so local AVIF URLs resolve once baseDir is loaded
  void assetBaseDir.value;
  return renderNoteMarkdown(props.content, resolveAssetUrl);
});

function handleClick(event: MouseEvent) {
  const target = event.target as HTMLElement | null;
  if (!target) return;

  if (target instanceof HTMLInputElement && target.dataset.checklistIdx !== undefined) {
    event.preventDefault();
    const idx = Number.parseInt(target.dataset.checklistIdx, 10);
    if (!Number.isNaN(idx)) {
      emit("toggleChecklist", idx);
    }
    return;
  }

  const img = target.closest("img[data-note-img-src]") as HTMLImageElement | null;
  if (img?.dataset.noteImgSrc) {
    event.preventDefault();
    emit("openImage", {
      src: img.dataset.noteImgSrc,
      alt: img.dataset.noteImgAlt || "Imagen de nota",
    });
    return;
  }

  const anchor = target.closest("a[data-note-external-href]") as HTMLAnchorElement | null;
  if (anchor?.dataset.noteExternalHref) {
    const href = anchor.dataset.noteExternalHref;
    if (/^https?:\/\//i.test(href)) {
      event.preventDefault();
      if (isTauriRuntime()) {
        void openExternalUrl(href);
      } else {
        window.open(href, "_blank", "noopener,noreferrer");
      }
    }
  }
}
</script>

<template>
  <div
    class="note-markdown-prose min-h-[22rem] cursor-text select-text overflow-y-auto px-5 py-4 text-sm leading-relaxed text-surface-800 dark:text-surface-100"
    @click="handleClick"
  >
    <p
      v-if="!content.trim()"
      class="text-xs italic text-surface-400 dark:text-surface-500"
    >
      Empieza a escribir para ver la vista previa en Markdown...
    </p>
    <div v-else v-html="renderedHtml" />
  </div>
</template>

<style scoped>
.note-markdown-prose :deep(h1) {
  font-size: 1.45rem;
  font-weight: 700;
  margin: 0.75rem 0 0.5rem;
  line-height: 1.3;
}
.note-markdown-prose :deep(h2) {
  font-size: 1.2rem;
  font-weight: 600;
  margin: 0.7rem 0 0.4rem;
  line-height: 1.35;
}
.note-markdown-prose :deep(h3) {
  font-size: 1.02rem;
  font-weight: 600;
  margin: 0.6rem 0 0.35rem;
}
.note-markdown-prose :deep(p) {
  margin: 0.45rem 0;
}
.note-markdown-prose :deep(ul) {
  list-style-type: disc;
  padding-left: 1.35rem;
  margin: 0.45rem 0;
}
.note-markdown-prose :deep(ol) {
  list-style-type: decimal;
  padding-left: 1.35rem;
  margin: 0.45rem 0;
}
.note-markdown-prose :deep(li:has(> input[type="checkbox"])) {
  list-style-type: none;
  margin-left: -1.15rem;
}
.note-markdown-prose :deep(blockquote) {
  border-left: 3px solid rgb(100 116 139 / 0.45);
  padding-left: 0.85rem;
  margin: 0.5rem 0;
  opacity: 0.85;
}
.note-markdown-prose :deep(:not(pre) > code) {
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.82em;
  padding: 0.1rem 0.35rem;
  border-radius: 0.3rem;
  background: rgb(148 163 184 / 0.18);
}
.note-markdown-prose :deep(hr) {
  border-color: rgb(148 163 184 / 0.25);
  margin: 0.85rem 0;
}
.note-markdown-prose :deep(table) {
  width: 100%;
  border-collapse: collapse;
  margin: 0.6rem 0;
  font-size: 0.82rem;
}
.note-markdown-prose :deep(th),
.note-markdown-prose :deep(td) {
  border: 1px solid rgb(148 163 184 / 0.3);
  padding: 0.35rem 0.6rem;
  text-align: left;
}
</style>
