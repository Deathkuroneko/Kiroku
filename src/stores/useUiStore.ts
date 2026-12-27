import { computed, ref, watch } from "vue";
import { defineStore } from "pinia";
import { useStorage } from "@vueuse/core";
import type { BackupHealthDto } from "@/types/system";
import {
  getBackupHealth,
  getSetting,
  isTauriRuntime,
  privacyGetPinStatus,
  setSetting,
} from "@/api";

export type AppSection =
  | "tech"
  | "media"
  | "links"
  | "notes"
  | "vault"
  | "overview"
  | "backups"
  | "settings"
  | "search";
export type DefaultStartView = "tech" | "media" | "links" | "notes" | "overview";
export type ThemeMode = "dark" | "light";
export type UiScale = 90 | 100 | 110 | 120;

const SETTING_THEME_KEY = "ui.theme";
const SETTING_SIDEBAR_KEY = "ui.sidebarCollapsed";
const SETTING_UI_SCALE_KEY = "ui_scale";
const SETTING_START_VIEW_KEY = "default_start_view";

const VALID_SCALES: UiScale[] = [90, 100, 110, 120];
const VALID_START_VIEWS: DefaultStartView[] = ["tech", "media", "links", "notes", "overview"];

export const useUiStore = defineStore("ui", () => {
  const theme = useStorage<ThemeMode>("kiroku:theme", "dark");
  const uiScale = useStorage<UiScale>("kiroku:ui-scale", 100);
  const defaultStartView = useStorage<DefaultStartView>("kiroku:default-start-view", "tech");
  const sidebarCollapsed = useStorage<boolean>("kiroku:sidebar-collapsed", false);
  const vaultVisible = ref<boolean>(true);
  const hasVaultPin = ref<boolean>(false);
  const pinPromptOpen = ref<boolean>(false);
  const backupHealth = ref<BackupHealthDto | null>(null);
  const activeSection = ref<AppSection>(defaultStartView.value);
  const lastSafeSection = ref<Exclude<AppSection, "vault">>(defaultStartView.value);
  let hasUserNavigated = false;

  const isDark = computed(() => theme.value === "dark");
  const privacyMode = computed(() => !vaultVisible.value);

  function applyThemeClass(mode: ThemeMode) {
    if (typeof document === "undefined") return;
    document.documentElement.classList.toggle("dark", mode === "dark");
  }

  function applyUiScale(scale: UiScale) {
    if (typeof document === "undefined") return;
    document.documentElement.style.fontSize = `${(scale / 100) * 16}px`;
  }

  async function persistSetting(key: string, value: unknown) {
    if (!isTauriRuntime()) return;
    try {
      await setSetting(key, value);
    } catch {
      // Fallback remains persisted in localStorage
    }
  }

  async function hydrateFromSettings() {
    if (!isTauriRuntime()) return;
    try {
      const savedTheme = await getSetting<ThemeMode>(SETTING_THEME_KEY);
      if (savedTheme === "dark" || savedTheme === "light") {
        theme.value = savedTheme;
      }
      const savedSidebar = await getSetting<boolean>(SETTING_SIDEBAR_KEY);
      if (typeof savedSidebar === "boolean") {
        sidebarCollapsed.value = savedSidebar;
      }
      const savedScale = await getSetting<number>(SETTING_UI_SCALE_KEY);
      if (typeof savedScale === "number" && VALID_SCALES.includes(savedScale as UiScale)) {
        uiScale.value = savedScale as UiScale;
      }
      const savedStart = await getSetting<string>(SETTING_START_VIEW_KEY);
      if (
        typeof savedStart === "string" &&
        VALID_START_VIEWS.includes(savedStart as DefaultStartView)
      ) {
        defaultStartView.value = savedStart as DefaultStartView;
        if (!hasUserNavigated) {
          activeSection.value = defaultStartView.value;
          lastSafeSection.value = defaultStartView.value;
        }
      }
      const pinConfigured = await privacyGetPinStatus();
      hasVaultPin.value = pinConfigured;
      if (pinConfigured) {
        vaultVisible.value = false;
      }
      void refreshBackupHealth();
    } catch {
      // Keep localStorage defaults if DB settings unavailable
    }
  }

  async function refreshBackupHealth() {
    if (!isTauriRuntime()) return;
    try {
      backupHealth.value = await getBackupHealth();
    } catch {
      // Keep previous indicator state on transient error
    }
  }

  async function refreshPinStatus() {
    if (!isTauriRuntime()) return;
    try {
      hasVaultPin.value = await privacyGetPinStatus();
    } catch {
      // Ignore transient errors
    }
  }

  watch(
    theme,
    (newTheme) => {
      applyThemeClass(newTheme);
    },
    { immediate: true },
  );

  watch(
    uiScale,
    (newScale) => {
      applyUiScale(newScale);
    },
    { immediate: true },
  );

  watch(vaultVisible, (visible) => {
    if (!visible && activeSection.value === "vault") {
      activeSection.value = lastSafeSection.value;
    }
  });

  function setTheme(mode: ThemeMode) {
    theme.value = mode;
    void persistSetting(SETTING_THEME_KEY, mode);
  }

  function setUiScale(scale: UiScale) {
    uiScale.value = scale;
    void persistSetting(SETTING_UI_SCALE_KEY, scale);
  }

  function setDefaultStartView(view: DefaultStartView) {
    defaultStartView.value = view;
    void persistSetting(SETTING_START_VIEW_KEY, view);
  }

  function toggleTheme() {
    setTheme(theme.value === "dark" ? "light" : "dark");
  }

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
    void persistSetting(SETTING_SIDEBAR_KEY, sidebarCollapsed.value);
  }

  function setActiveSection(section: AppSection) {
    if (section === "vault" && !vaultVisible.value) {
      return;
    }
    hasUserNavigated = true;
    activeSection.value = section;
    if (section !== "vault" && section !== "search") {
      lastSafeSection.value = section;
    }
  }

  function toggleVaultVisibility() {
    if (vaultVisible.value) {
      vaultVisible.value = false;
      return;
    }
    if (hasVaultPin.value) {
      pinPromptOpen.value = true;
    } else {
      vaultVisible.value = true;
    }
  }

  function unlockVault() {
    vaultVisible.value = true;
    pinPromptOpen.value = false;
  }

  function hideVault() {
    vaultVisible.value = false;
  }

  return {
    theme,
    uiScale,
    defaultStartView,
    isDark,
    sidebarCollapsed,
    vaultVisible,
    hasVaultPin,
    pinPromptOpen,
    backupHealth,
    privacyMode,
    activeSection,
    hydrateFromSettings,
    refreshPinStatus,
    refreshBackupHealth,
    setTheme,
    setUiScale,
    setDefaultStartView,
    toggleTheme,
    toggleSidebar,
    setActiveSection,
    toggleVaultVisibility,
    unlockVault,
    hideVault,
  };
});
