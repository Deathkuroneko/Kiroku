<script setup lang="ts">
import { computed, ref } from "vue";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import { MoreVertical, Pencil, Trash2 } from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { MediaItemDto } from "@/types/media";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import {
  formatMediaMetadataSummary,
  getMediaStatusMeta,
  getMediaSubtypeMeta,
} from "@/features/media/constants/mediaOptions";

const props = defineProps<{
  item: MediaItemDto;
  isHighlighted: boolean;
}>();

const emit = defineEmits<{
  select: [item: MediaItemDto];
  edit: [item: MediaItemDto];
  trash: [item: MediaItemDto];
}>();

const core = useCoreStore();
const { resolveAssetUrl } = useAssetUrl();
const menuRef = ref<InstanceType<typeof Menu> | null>(null);

const thumbUrl = computed(() => resolveAssetUrl(props.item.cover_thumb_path));
const statusMeta = computed(() => getMediaStatusMeta(props.item.status));
const subtypeMeta = computed(() => getMediaSubtypeMeta(props.item.subtype));
const metaSummary = computed(() => formatMediaMetadataSummary(props.item));

const resolvedTags = computed<Tag[]>(() =>
  props.item.tag_ids
    .map((id) => core.tagMap.get(id))
    .filter((t): t is Tag => t !== undefined),
);

const menuItems = computed<MenuItem[]>(() => [
  {
    label: "Editar",
    lucideIcon: Pencil,
    command: () => emit("edit", props.item),
  },
  {
    label: "Mover a papelera",
    lucideIcon: Trash2,
    danger: true,
    command: () => emit("trash", props.item),
  },
]);

function toggleMenu(event: Event) {
  menuRef.value?.toggle(event);
}
</script>

<template>
  <article
    role="button"
    tabindex="0"
    :class="[
      'group relative aspect-[2/3] w-full cursor-pointer overflow-hidden rounded-xl border bg-surface-900 shadow-xs transition-all duration-200 hover:-translate-y-0.5 hover:border-primary-500/70 hover:shadow-lg',
      isHighlighted
        ? 'border-primary-500 ring-2 ring-primary-500/40'
        : 'border-surface-200 dark:border-surface-800',
    ]"
    @click="emit('select', item)"
    @keydown.enter.prevent="emit('select', item)"
    @keydown.space.prevent="emit('select', item)"
  >
    <!-- Full-Bleed Poster Cover or Sober Fallback -->
    <img
      v-if="thumbUrl"
      :src="thumbUrl"
      :alt="item.title"
      class="h-full w-full object-cover transition-transform duration-300 group-hover:scale-[1.04]"
      loading="lazy"
    />
    <div
      v-else
      class="flex h-full w-full flex-col items-center justify-center bg-gradient-to-b from-surface-700 via-surface-800 to-surface-950 pb-16 text-surface-400"
    >
      <component :is="subtypeMeta.icon" class="h-12 w-12 opacity-60" :stroke-width="1.5" />
    </div>

    <!-- Subtle Top Scrim for Control Legibility -->
    <div
      class="pointer-events-none absolute inset-x-0 top-0 h-16 bg-gradient-to-b from-black/65 via-black/25 to-transparent"
    />

    <!-- Bottom Dark Scrim for Crisp Poster Readability -->
    <div
      class="pointer-events-none absolute inset-x-0 bottom-0 h-[62%] bg-gradient-to-t from-black/95 via-black/70 to-transparent"
    />

    <!-- Top-Left: Compact Status Pill with Colored Side Indicator -->
    <span
      class="absolute top-2.5 left-2.5 z-10 inline-flex items-center gap-1.5 rounded-md border border-white/15 bg-black/75 py-1 pr-2 pl-1.5 text-[10px] font-bold tracking-wider text-white uppercase shadow-xs backdrop-blur-xs"
    >
      <span :class="['h-2.5 w-1 shrink-0 rounded-full', statusMeta.accentBarClass]" />
      <span>{{ statusMeta.label }}</span>
    </span>

    <!-- Top-Right: Context Menu Button (⋮) -->
    <div class="absolute top-2 right-2 z-10" @click.stop>
      <button
        type="button"
        aria-label="Opciones de ficha"
        title="Opciones"
        class="flex h-7 w-7 cursor-pointer items-center justify-center rounded-lg border border-white/20 bg-black/65 text-white shadow-xs backdrop-blur-xs transition-colors hover:bg-black/85"
        @click="toggleMenu"
      >
        <MoreVertical class="h-4 w-4" :stroke-width="2" />
      </button>

      <Menu ref="menuRef" :model="menuItems" popup>
        <template #item="{ item: menuItem, props: itemProps }">
          <a
            v-bind="itemProps.action"
            :class="[
              'flex items-center gap-2 text-xs',
              menuItem.danger ? 'text-rose-600 dark:text-rose-400' : '',
            ]"
          >
            <component :is="menuItem.lucideIcon" v-if="menuItem.lucideIcon" class="h-3.5 w-3.5 shrink-0" />
            <span>{{ menuItem.label }}</span>
          </a>
        </template>
      </Menu>
    </div>

    <!-- Bottom Overlay: Title, Metadata, Synopsis Excerpt, Compact Colored Tags -->
    <div class="absolute inset-x-0 bottom-0 z-10 flex flex-col gap-1.5 p-3">
      <h3 class="line-clamp-2 text-sm font-bold leading-snug text-white drop-shadow-xs">
        {{ item.title }}
      </h3>

      <p v-if="metaSummary" class="truncate text-[11px] font-medium text-white/80">
        {{ metaSummary }}
      </p>

      <p
        v-if="item.synopsis"
        class="line-clamp-2 text-[11px] leading-snug text-white/70"
      >
        {{ item.synopsis }}
      </p>

      <div v-if="resolvedTags.length > 0" class="flex flex-wrap items-center gap-1 pt-0.5">
        <span
          v-for="tag in resolvedTags.slice(0, 3)"
          :key="tag.id"
          class="inline-flex max-w-full items-center gap-1 rounded-full border border-white/20 bg-black/60 px-2 py-0.5 text-[10px] font-medium leading-none text-white/95 backdrop-blur-xs"
        >
          <span :class="['h-1.5 w-1.5 shrink-0 rounded-full', getTagColorStyle(tag.color).dotClass]" />
          <span class="truncate">{{ tag.name_es }}</span>
        </span>
        <span
          v-if="resolvedTags.length > 3"
          class="rounded-full border border-white/15 bg-black/55 px-1.5 py-0.5 text-[10px] font-semibold leading-none text-white/80 backdrop-blur-xs"
        >
          +{{ resolvedTags.length - 3 }}
        </span>
      </div>
    </div>
  </article>
</template>
