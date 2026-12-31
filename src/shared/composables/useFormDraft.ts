import { computed, ref, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import { useConfirm } from "primevue/useconfirm";

export interface UseFormDraftOptions<T> {
  storageKey: string;
  isOpen: () => boolean;
  isEditing: () => boolean;
  getState: () => T;
  applyState: (state: T) => void;
  getEmptyState: () => T;
  debounceMs?: number;
  onClearDraft?: () => void;
}

function readDraftRaw(key: string): string | null {
  try {
    return window.sessionStorage.getItem(key);
  } catch {
    return null;
  }
}

function writeDraftRaw(key: string, value: string): void {
  try {
    window.sessionStorage.setItem(key, value);
  } catch {
    // Ignore storage quota or private-mode errors
  }
}

function removeDraftRaw(key: string): void {
  try {
    window.sessionStorage.removeItem(key);
  } catch {
    // Ignore storage errors
  }
}

/**
 * Reusable form protection & creation-draft composable:
 * - Creation mode: debounced persistence in `sessionStorage`, automatic restoration on reopen,
 *   `draftRestored` / `hasActiveDraft` indicators, and `clearDraft()` reset.
 * - Edit mode: never loads or overwrites creation drafts; tracks `isDirty` against initial
 *   snapshot and prompts with PrimeVue `ConfirmDialog` before discarding unsaved edits.
 */
export function useFormDraft<T>(options: UseFormDraftOptions<T>) {
  const confirm = useConfirm();

  const draftRestored = ref(false);
  const hasActiveDraft = ref(false);
  const initialSnapshot = ref("");
  let emptyBaseline = "";
  let hydrating = false;

  const currentSerialized = computed(() => JSON.stringify(options.getState()));
  const isDirty = computed(
    () => initialSnapshot.value !== "" && currentSerialized.value !== initialSnapshot.value,
  );

  function persistCreationNow() {
    if (hydrating || options.isEditing()) return;
    const serialized = currentSerialized.value;
    if (serialized !== emptyBaseline) {
      writeDraftRaw(options.storageKey, serialized);
      hasActiveDraft.value = true;
    } else {
      removeDraftRaw(options.storageKey);
      hasActiveDraft.value = false;
      draftRestored.value = false;
    }
  }

  const persistDebounced = useDebounceFn(() => {
    if (!options.isOpen()) return;
    persistCreationNow();
  }, options.debounceMs ?? 250);

  watch(currentSerialized, () => {
    if (hydrating || !options.isOpen() || options.isEditing()) return;
    void persistDebounced();
  });

  /**
   * Call during creation hydration: restores a saved draft from `sessionStorage` if present,
   * otherwise applies `getEmptyState()`. Returns the restored draft (or null if none).
   */
  function initCreationSession(): T | null {
    hydrating = true;
    try {
      const emptyState = options.getEmptyState();
      options.applyState(emptyState);
      emptyBaseline = JSON.stringify(options.getState());

      const raw = readDraftRaw(options.storageKey);
      if (raw && raw !== emptyBaseline) {
        try {
          const parsed = JSON.parse(raw) as T;
          options.applyState(parsed);
          initialSnapshot.value = emptyBaseline;
          draftRestored.value = true;
          hasActiveDraft.value = true;
          return parsed;
        } catch {
          removeDraftRaw(options.storageKey);
        }
      }

      initialSnapshot.value = emptyBaseline;
      draftRestored.value = false;
      hasActiveDraft.value = false;
      return null;
    } finally {
      hydrating = false;
    }
  }

  /**
   * Call right after hydrating an existing record in Edit mode.
   */
  function initEditSession(): void {
    hydrating = true;
    try {
      initialSnapshot.value = JSON.stringify(options.getState());
      draftRestored.value = false;
      hasActiveDraft.value = false;
    } finally {
      hydrating = false;
    }
  }

  /**
   * Flushes pending creation draft right before closing (so edits within debounce window aren't lost).
   */
  function flushDraft(): void {
    if (!options.isEditing()) {
      persistCreationNow();
    }
  }

  /**
   * Clears the creation draft, resets all fields to empty state, and removes `sessionStorage` key.
   */
  function clearDraft(): void {
    hydrating = true;
    try {
      options.onClearDraft?.();
      removeDraftRaw(options.storageKey);
      options.applyState(options.getEmptyState());
      emptyBaseline = JSON.stringify(options.getState());
      initialSnapshot.value = emptyBaseline;
      draftRestored.value = false;
      hasActiveDraft.value = false;
    } finally {
      hydrating = false;
    }
  }

  /**
   * Call after a successful save. Clears creation draft and resets dirty baseline.
   */
  function clearOnSave(): void {
    if (!options.isEditing()) {
      removeDraftRaw(options.storageKey);
    }
    draftRestored.value = false;
    hasActiveDraft.value = false;
    initialSnapshot.value = JSON.stringify(options.getState());
  }

  /**
   * Unified close handler for `×` button and `Cancelar`:
   * - Edit mode with unsaved changes: confirms discard via `ConfirmDialog`.
   * - Edit mode clean: closes immediately.
   * - Creation mode: flushes draft to `sessionStorage` and closes immediately.
   */
  function requestClose(onClose: () => void): void {
    if (options.isEditing() && isDirty.value) {
      confirm.require({
        header: "Cambios sin guardar",
        message: "Tienes cambios sin guardar. ¿Descartar cambios?",
        acceptLabel: "Descartar",
        rejectLabel: "Seguir editando",
        acceptClass: "p-button-danger p-button-sm",
        rejectClass: "p-button-secondary p-button-text p-button-sm",
        accept: () => {
          onClose();
        },
      });
      return;
    }

    if (!options.isEditing()) {
      flushDraft();
    }
    onClose();
  }

  return {
    isDirty,
    draftRestored,
    hasActiveDraft,
    initCreationSession,
    initEditSession,
    flushDraft,
    clearDraft,
    clearOnSave,
    requestClose,
  };
}
