import type { Tag } from "@/types/core";

export type NoteSortBy = "recent" | "title_asc" | "favorites_first";

export interface NoteSubtopicDto {
  id: string;
  topic_id: string;
  name: string;
  is_system_default: boolean;
  sort_order: number;
  active_count: number;
}

export interface NoteTopicTreeDto {
  id: string;
  name: string;
  color: string | null;
  sort_order: number;
  default_subtopic_id: string | null;
  direct_count: number;
  total_count: number;
  subtopics: NoteSubtopicDto[];
}

export interface NotesTreeResponseDto {
  topics: NoteTopicTreeDto[];
  total_active: number;
  uncategorized_count: number;
  trash_count: number;
}

export interface SaveNoteTopicInput {
  id?: string | null;
  name: string;
  color?: string | null;
}

export interface SaveNoteSubtopicInput {
  id?: string | null;
  topic_id: string;
  name: string;
}

export interface NoteAttachmentDto {
  id: string;
  note_id: string | null;
  file_path: string;
  thumb_path: string;
  created_at: string;
}

export interface NoteSummaryDto {
  id: string;
  topic_id: string | null;
  topic_name: string | null;
  topic_color: string | null;
  subtopic_id: string | null;
  subtopic_name: string | null;
  is_direct_in_topic: boolean;
  title: string;
  excerpt: string;
  is_favorite: boolean;
  attachments_count: number;
  tags: Tag[];
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface NoteDetailDto {
  id: string;
  topic_id: string | null;
  topic_name: string | null;
  topic_color: string | null;
  subtopic_id: string | null;
  subtopic_name: string | null;
  is_direct_in_topic: boolean;
  title: string;
  content: string;
  is_favorite: boolean;
  attachments: NoteAttachmentDto[];
  tags: Tag[];
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface SaveNoteInput {
  id?: string | null;
  topic_id?: string | null;
  subtopic_id?: string | null;
  title: string;
  content: string;
  is_favorite: boolean;
  tag_ids: string[];
  attachment_ids: string[];
}

export interface NoteFilterQuery {
  topic_id?: string | null;
  subtopic_id?: string | null;
  direct_only: boolean;
  uncategorized_only: boolean;
  tag_id?: string | null;
  favorites_only: boolean;
  search?: string | null;
  sort_by?: NoteSortBy | null;
  page: number;
  page_size: number;
}

export interface PaginatedNotesDto {
  items: NoteSummaryDto[];
  total: number;
  page: number;
  page_size: number;
  total_pages: number;
}
