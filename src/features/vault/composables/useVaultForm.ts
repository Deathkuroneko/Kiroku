import { reactive, ref, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import { useToast } from "primevue/usetoast";

import type { Attachment } from "@/types/core";
import type {
  VaultDuplicateCandidate,
  VaultItemDto,
  VaultItemInput,
  VaultStatus,
} from "@/types/vault";
import { isTauriRuntime, vaultCheckDuplicates } from "@/api";
import { useVaultStore } from "@/stores/useVaultStore";
import { useDrawerCoverLifecycle } from "@/shared/composables/useDrawerCoverLifecycle";
import type { PairItem } from "@/shared/components/DynamicPairsEditor.vue";
import type { VaultStorageModel } from "@/features/vault/components/VaultStorageFields.vue";

function opt(val: string): string | null {
  const t = val.trim();
  return t.length > 0 ? t : null;
}

export function useVaultForm(
  isOpen: () => boolean,
  getEditingItem: () => VaultItemDto | null,
  onSaved: () => void,
) {
  const vault = useVaultStore();
  const toast = useToast();

  const saving = ref(false);
  const duplicates = ref<VaultDuplicateCandidate[]>([]);
  const coverAttachment = ref<Attachment | null>(null);
  const linkPairs = ref<PairItem[]>([]);
  const customPairs = ref<PairItem[]>([]);

  const { activeUploadJobId, resetForSession, completeOnSave } =
    useDrawerCoverLifecycle("vault", isOpen, coverAttachment);

  const form = reactive({
    title: "",
    alt_title_en: "",
    alt_title_jp: "",
    alt_title_romaji: "",
    aliases_text: "",
    status: "pending" as VaultStatus,
    version_label: "",
    rating: null as number | null,
    description: "",
    notes: "",
    tag_ids: [] as string[],
  });

  const storage = ref<VaultStorageModel>({
    execution_type: "portable",
    storage_status: "none",
    storage_root_id: null,
    relative_folder: "",
    file_name: "",
    file_ext: "",
    file_size_bytes: null,
  });

  function hydrate(item: VaultItemDto | null) {
    resetForSession(item?.attachment_id ?? null);
    duplicates.value = [];
    form.title = item?.title ?? "";
    form.alt_title_en = item?.alt_title_en ?? "";
    form.alt_title_jp = item?.alt_title_jp ?? "";
    form.alt_title_romaji = item?.alt_title_romaji ?? "";
    form.aliases_text = item?.aliases_text ?? "";
    form.status = item?.status ?? "pending";
    form.version_label = item?.version_label ?? "";
    form.rating = item?.rating ?? null;
    form.description = item?.description ?? "";
    form.notes = item?.notes ?? "";
    form.tag_ids = item ? [...item.tag_ids] : [];

    coverAttachment.value =
      item?.attachment_id && item.cover_path && item.cover_thumb_path
        ? {
            id: item.attachment_id,
            sha256_hash: "",
            category: "vault",
            relative_path: item.cover_path,
            thumb_path: item.cover_thumb_path,
            width: null,
            height: null,
            size_bytes: null,
            created_at: item.created_at,
          }
        : null;

    storage.value = {
      execution_type: item?.execution_type ?? "portable",
      storage_status: item?.storage_status ?? "none",
      storage_root_id: item?.storage_root_id ?? null,
      relative_folder: item?.relative_folder ?? "",
      file_name: item?.file_name ?? "",
      file_ext: item?.file_ext ?? "",
      file_size_bytes: item?.file_size_bytes ?? null,
    };

    linkPairs.value = (item?.links ?? []).map((l) => ({ first: l.label, second: l.url }));
    customPairs.value = (item?.custom_fields ?? []).map((f) => ({
      first: f.key,
      second: f.value,
    }));
  }

  watch(
    () => [isOpen(), getEditingItem()] as const,
    ([open, item]) => {
      if (open) hydrate(item);
    },
    { immediate: true },
  );

  const checkDupDebounced = useDebounceFn(async (titleVal: string) => {
    if (!isOpen() || !isTauriRuntime() || titleVal.trim().length < 2) {
      duplicates.value = [];
      return;
    }
    try {
      duplicates.value = await vaultCheckDuplicates(titleVal.trim(), getEditingItem()?.id);
    } catch {
      duplicates.value = [];
    }
  }, 300);

  watch(
    () => form.title,
    (val) => {
      void checkDupDebounced(val);
    },
  );

  async function submit() {
    if (!form.title.trim()) {
      toast.add({
        severity: "warn",
        summary: "Título obligatorio",
        detail: "Escribe el título principal antes de guardar.",
        life: 3000,
      });
      return;
    }

    saving.value = true;
    try {
      const payload: VaultItemInput = {
        title: form.title.trim(),
        alt_title_en: opt(form.alt_title_en),
        alt_title_jp: opt(form.alt_title_jp),
        alt_title_romaji: opt(form.alt_title_romaji),
        aliases_text: opt(form.aliases_text),
        status: form.status,
        version_label: opt(form.version_label),
        rating: form.rating,
        description: opt(form.description),
        notes: opt(form.notes),
        attachment_id: coverAttachment.value?.id ?? null,
        execution_type: storage.value.execution_type,
        storage_status: storage.value.storage_status,
        storage_root_id: storage.value.storage_root_id,
        relative_folder: opt(storage.value.relative_folder),
        file_name: opt(storage.value.file_name),
        file_ext: opt(storage.value.file_ext),
        file_size_bytes: storage.value.file_size_bytes,
        links: linkPairs.value
          .filter((p) => p.second.trim().length > 0)
          .map((p) => ({ label: p.first.trim() || p.second.trim(), url: p.second.trim() })),
        custom_fields: customPairs.value
          .filter((p) => p.first.trim().length > 0)
          .map((p) => ({ key: p.first.trim(), value: p.second.trim() })),
        tag_ids: form.tag_ids,
      };

      const editing = getEditingItem();
      const saved = await vault.saveItem(payload, editing?.id);
      const pendingCover = completeOnSave(saved.id, saved.attachment_id, payload.title);
      toast.add({
        severity: "success",
        summary: editing ? "Registro actualizado" : "Registro creado",
        detail: pendingCover
          ? `${payload.title} · Portada procesándose en segundo plano`
          : payload.title,
        life: 2800,
      });
      onSaved();
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error guardando en Vault",
        detail: err instanceof Error ? err.message : String(err),
        life: 4000,
      });
    } finally {
      saving.value = false;
    }
  }

  return {
    saving,
    duplicates,
    coverAttachment,
    activeUploadJobId,
    linkPairs,
    customPairs,
    form,
    storage,
    submit,
  };
}
