<script setup lang="ts">
import { computed, type Component } from "vue";
import { useUiStore, type AppSection } from "@/stores/useUiStore";
import AppShell from "@/shared/AppShell.vue";
import SearchResultsView from "@/shared/components/SearchResultsView.vue";
import TechView from "@/features/tech/TechView.vue";
import MediaView from "@/features/media/MediaView.vue";
import VaultView from "@/features/vault/VaultView.vue";
import BackupsView from "@/features/backups/BackupsView.vue";
import SettingsView from "@/features/settings/SettingsView.vue";

const ui = useUiStore();

const viewMap: Record<AppSection, Component> = {
  tech: TechView,
  media: MediaView,
  vault: VaultView,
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
