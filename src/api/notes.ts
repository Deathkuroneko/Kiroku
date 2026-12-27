import { invoke } from "@tauri-apps/api/core";
import type {
  NoteAttachmentDto,
  NoteDetailDto,
  NoteFilterQuery,
  NoteSubtopicDto,
  NoteSummaryDto,
  NoteTopicTreeDto,
  NotesTreeResponseDto,
  PaginatedNotesDto,
  SaveNoteInput,
  SaveNoteSubtopicInput,
  SaveNoteTopicInput,
} from "@/types/notes";

export async function notesGetTree(): Promise<NotesTreeResponseDto> {
  return invoke<NotesTreeResponseDto>("notes_get_tree");
}

export async function notesSaveTopic(input: SaveNoteTopicInput): Promise<NoteTopicTreeDto> {
  return invoke<NoteTopicTreeDto>("notes_save_topic", { input });
}

export async function notesSoftDeleteTopic(topicId: string): Promise<number> {
  return invoke<number>("notes_soft_delete_topic", { topicId });
}

export async function notesSaveSubtopic(
  input: SaveNoteSubtopicInput,
): Promise<NoteSubtopicDto> {
  return invoke<NoteSubtopicDto>("notes_save_subtopic", { input });
}

export async function notesSoftDeleteSubtopic(subtopicId: string): Promise<number> {
  return invoke<number>("notes_soft_delete_subtopic", { subtopicId });
}

export async function notesList(query: NoteFilterQuery): Promise<PaginatedNotesDto> {
  return invoke<PaginatedNotesDto>("notes_list", { query });
}

export async function notesGetById(id: string): Promise<NoteDetailDto | null> {
  return invoke<NoteDetailDto | null>("notes_get_by_id", { id });
}

export async function notesSave(input: SaveNoteInput): Promise<NoteDetailDto> {
  return invoke<NoteDetailDto>("notes_save", { input });
}

export async function notesToggleFavorite(id: string): Promise<NoteDetailDto | null> {
  return invoke<NoteDetailDto | null>("notes_toggle_favorite", { id });
}

export async function notesUploadImageBytes(
  bytes: number[],
  noteId?: string | null,
  jobId?: string | null,
): Promise<NoteAttachmentDto> {
  return invoke<NoteAttachmentDto>("notes_upload_image_bytes", {
    bytes,
    noteId: noteId ?? null,
    jobId: jobId ?? null,
  });
}

export async function notesUploadImagePath(
  sourcePath: string,
  noteId?: string | null,
  jobId?: string | null,
): Promise<NoteAttachmentDto> {
  return invoke<NoteAttachmentDto>("notes_upload_image_path", {
    sourcePath,
    noteId: noteId ?? null,
    jobId: jobId ?? null,
  });
}

export async function notesSoftDelete(id: string): Promise<boolean> {
  return invoke<boolean>("notes_soft_delete", { id });
}

export async function notesRestore(id: string): Promise<NoteDetailDto | null> {
  return invoke<NoteDetailDto | null>("notes_restore", { id });
}

export async function notesHardDelete(id: string): Promise<boolean> {
  return invoke<boolean>("notes_hard_delete", { id });
}

export async function notesListTrash(): Promise<NoteSummaryDto[]> {
  return invoke<NoteSummaryDto[]>("notes_list_trash");
}

export async function notesEmptyTrash(): Promise<number> {
  return invoke<number>("notes_empty_trash");
}

export async function exportNoteText(
  noteId: string,
  targetPath: string,
  format: "txt" | "md",
): Promise<void> {
  await invoke<void>("notes_export_text", {
    noteId,
    targetPath,
    format,
  });
}

export async function exportNoteZip(
  noteId: string,
  targetPath: string,
): Promise<number> {
  return invoke<number>("notes_export_zip", {
    noteId,
    targetPath,
  });
}
