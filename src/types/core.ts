export type AttachmentCategory = "tech" | "media" | "vault";

export interface Attachment {
  id: string;
  sha256_hash: string;
  category: AttachmentCategory;
  relative_path: string;
  thumb_path: string;
  width: number | null;
  height: number | null;
  size_bytes: number | null;
  created_at: string;
}

export type StorageLocationType = "pc" | "server" | "external";

export interface StorageRoot {
  id: string;
  name: string;
  location_type: StorageLocationType;
  path_windows: string | null;
  path_linux: string | null;
  notes: string | null;
  created_at: string;
  updated_at: string;
}

export interface StorageRootInput {
  name: string;
  location_type: StorageLocationType;
  path_windows?: string | null;
  path_linux?: string | null;
  notes?: string | null;
}

export interface Tag {
  id: string;
  color: string;
  name_es: string;
  name_en: string | null;
  name_jp: string | null;
  name_romaji: string | null;
  aliases_text: string | null;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface TagInput {
  color?: string | null;
  name_es: string;
  name_en?: string | null;
  name_jp?: string | null;
  name_romaji?: string | null;
  aliases_text?: string | null;
}

export interface ImportV1Summary {
  tags_imported: number;
  tech_snippets_imported: number;
  media_items_imported: number;
  images_linked: number;
  warnings: string[];
}
