<script setup lang="ts">
import { computed, defineAsyncComponent, type Component } from "vue";
import { useUiStore, type AppSection } from "@/stores/useUiStore";
import AppShell from "@/shared/AppShell.vue";
import SearchResultsView from "@/shared/components/SearchResultsView.vue";
import TechView from "@/features/tech/TechView.vue";
import MediaView from "@/features/media/MediaView.vue";
import VaultView from "@/features/vault/VaultView.vue";

const LinksView = defineAsyncComponent(
  () => import("@/features/links/LinksView.vue"),
);
const NotesView = defineAsyncComponent(
  () => import("@/features/notes/NotesView.vue"),
);
const SystemOverviewView = defineAsyncComponent(
  () => import("@/features/system/SystemOverviewView.vue"),
);
const BackupsView = defineAsyncComponent(
  () => import("@/features/backups/BackupsView.vue"),
);
const SettingsView = defineAsyncComponent(
  () => import("@/features/settings/SettingsView.vue"),
);

const ui = useUiStore();

const viewMap: Record<AppSection, Component> = {
  tech: TechView,
  media: MediaView,
  links: LinksView,
  notes: NotesView,
  vault: VaultView,
  overview: SystemOverviewView,
  backups: BackupsView,
  settings: SettingsView,
  search: SearchResultsView,
};

const activeComponent = computed(() => viewMap[ui.activeSection]);
</script>

<template>
  <AppShell>
    <component :is="activeComponent" />
  </AppShell>
</template>
