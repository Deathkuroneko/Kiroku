import { computed, ref, watch } from "vue";
import { defineStore } from "pinia";
import { useStorage } from "@vueuse/core";
import { getSetting, isTauriRuntime, privacyGetPinStatus, setSetting } from "@/api";

export type AppSection = "tech" | "media" | "vault" | "backups" | "settings" | "search";
export type ThemeMode = "dark" | "light";
export type UiScale = 90 | 100 | 110 | 120;

const SETTING_THEME_KEY = "ui.theme";
const SETTING_SIDEBAR_KEY = "ui.sidebarCollapsed";
const SETTING_UI_SCALE_KEY = "ui_scale";

const VALID_SCALES: UiScale[] = [90, 100, 110, 120];

export const useUiStore = defineStore("ui", () => {
  const theme = useStorage<ThemeMode>("kiroku:theme", "dark");
  const uiScale = useStorage<UiScale>("kiroku:ui-scale", 100);
  const sidebarCollapsed = useStorage<boolean>("kiroku:sidebar-collapsed", false);
  const vaultVisible = ref<boolean>(true);
  const hasVaultPin = ref<boolean>(false);
  const pinPromptOpen = ref<boolean>(false);
  const activeSection = ref<AppSection>("tech");
  const lastSafeSection = ref<Exclude<AppSection, "vault">>("tech");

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
      const pinConfigured = await privacyGetPinStatus();
      hasVaultPin.value = pinConfigured;
      if (pinConfigured) {
        vaultVisible.value = false;
      }
    } catch {
      // Keep localStorage defaults if DB settings unavailable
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
    isDark,
    sidebarCollapsed,
    vaultVisible,
    hasVaultPin,
    pinPromptOpen,
    privacyMode,
    activeSection,
    hydrateFromSettings,
    refreshPinStatus,
    setTheme,
    setUiScale,
    toggleTheme,
    toggleSidebar,
    setActiveSection,
    toggleVaultVisibility,
    unlockVault,
    hideVault,
  };
});
