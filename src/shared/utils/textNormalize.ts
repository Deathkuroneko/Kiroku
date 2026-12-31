/**
 * Mirrors Kiroku's Unicode normalization (NFD -> strip Latin combining marks -> NFC -> lowercase)
 * while preserving Japanese kana, kanji, and dakuten/handakuten marks.
 */
export function normalizeSearchText(input: string): string {
  return input
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .normalize("NFC")
    .toLowerCase()
    .trim();
}
