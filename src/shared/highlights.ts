import type { ArxivPaper, PdfHighlight, PdfHighlightColor, PdfHighlightRect } from './types';

export interface HighlightPaletteStyle {
  label: string;
  swatchClass: string;
  overlayClass: string;
  badgeClass: string;
}

export const HIGHLIGHT_PALETTE: Record<PdfHighlightColor, HighlightPaletteStyle> = {
  amber: {
    label: 'Yellow',
    swatchClass: 'border-amber-400 bg-amber-300',
    overlayClass: 'bg-amber-300/45',
    badgeClass: 'border-amber-200 bg-amber-50 text-amber-800',
  },
  emerald: {
    label: 'Green',
    swatchClass: 'border-emerald-400 bg-emerald-300',
    overlayClass: 'bg-emerald-300/40',
    badgeClass: 'border-emerald-200 bg-emerald-50 text-emerald-800',
  },
  sky: {
    label: 'Blue',
    swatchClass: 'border-sky-400 bg-sky-300',
    overlayClass: 'bg-sky-300/40',
    badgeClass: 'border-sky-200 bg-sky-50 text-sky-800',
  },
  rose: {
    label: 'Pink',
    swatchClass: 'border-rose-400 bg-rose-300',
    overlayClass: 'bg-rose-300/40',
    badgeClass: 'border-rose-200 bg-rose-50 text-rose-800',
  },
};

function clamp01(val: number): number {
  if (!Number.isFinite(val)) return 0;
  return Math.max(0, Math.min(1, val));
}

export function normalizeClientRects(
  clientRects: Array<{ left: number; top: number; width: number; height: number }>,
  pageBox: { left: number; top: number; width: number; height: number }
): PdfHighlightRect[] {
  if (pageBox.width <= 0 || pageBox.height <= 0) return [];
  const raw: PdfHighlightRect[] = [];
  for (const r of clientRects) {
    const x1 = clamp01((r.left - pageBox.left) / pageBox.width);
    const y1 = clamp01((r.top - pageBox.top) / pageBox.height);
    const x2 = clamp01((r.left + r.width - pageBox.left) / pageBox.width);
    const y2 = clamp01((r.top + r.height - pageBox.top) / pageBox.height);
    const w = x2 - x1;
    const h = y2 - y1;
    if (w > 0.002 && h > 0.002 && h < 0.25) {
      raw.push({ x: x1, y: y1, width: w, height: h });
    }
  }
  if (raw.length <= 1) return raw;

  // Merge adjacent/same-line rects so PDF highlights look seamless
  raw.sort((a, b) => (Math.abs(a.y - b.y) < 0.006 ? a.x - b.x : a.y - b.y));
  const merged: PdfHighlightRect[] = [];
  for (const r of raw) {
    const prev = merged[merged.length - 1];
    if (
      prev &&
      Math.abs(prev.y - r.y) < 0.006 &&
      Math.abs(prev.height - r.height) < 0.008 &&
      r.x <= prev.x + prev.width + 0.012
    ) {
      const right = Math.max(prev.x + prev.width, r.x + r.width);
      const bottom = Math.max(prev.y + prev.height, r.y + r.height);
      prev.y = Math.min(prev.y, r.y);
      prev.width = right - prev.x;
      prev.height = bottom - prev.y;
    } else {
      merged.push({ ...r });
    }
  }
  return merged;
}

export function normalizeDragBox(
  start: { x: number; y: number },
  end: { x: number; y: number },
  pageBox: { left: number; top: number; width: number; height: number }
): PdfHighlightRect | null {
  if (pageBox.width <= 0 || pageBox.height <= 0) return null;
  const x1 = clamp01((Math.min(start.x, end.x) - pageBox.left) / pageBox.width);
  const y1 = clamp01((Math.min(start.y, end.y) - pageBox.top) / pageBox.height);
  const x2 = clamp01((Math.max(start.x, end.x) - pageBox.left) / pageBox.width);
  const y2 = clamp01((Math.max(start.y, end.y) - pageBox.top) / pageBox.height);
  const width = x2 - x1;
  const height = y2 - y1;
  if (width < 0.012 || height < 0.012) return null;
  return { x: x1, y: y1, width, height };
}

export function sortHighlightsByReadingOrder(list: PdfHighlight[]): PdfHighlight[] {
  return [...list].sort((a, b) => {
    if (a.page !== b.page) return a.page - b.page;
    const ay = a.rects[0]?.y ?? 0;
    const by = b.rects[0]?.y ?? 0;
    if (Math.abs(ay - by) > 0.01) return ay - by;
    return (a.rects[0]?.x ?? 0) - (b.rects[0]?.x ?? 0);
  });
}

export function upsertHighlight(list: PdfHighlight[], item: PdfHighlight): PdfHighlight[] {
  const idx = list.findIndex((h) => h.id === item.id);
  const next = idx >= 0 ? list.map((h, i) => (i === idx ? item : h)) : [...list, item];
  return sortHighlightsByReadingOrder(next);
}

export function updateHighlight(
  list: PdfHighlight[],
  id: string,
  patch: Partial<Pick<PdfHighlight, 'color' | 'note' | 'quote'>>
): PdfHighlight[] {
  return list.map((h) => (h.id === id ? { ...h, ...patch } : h));
}

export function removeHighlight(list: PdfHighlight[], id: string): PdfHighlight[] {
  return list.filter((h) => h.id !== id);
}

export function formatHighlightsMarkdown(paper: ArxivPaper, highlights: PdfHighlight[]): string {
  const sorted = sortHighlightsByReadingOrder(highlights);
  const lines = [
    `# ${paper.title}`,
    `- **ID**: ${paper.id}`,
    `- **Authors**: ${paper.authors.join(', ') || 'Unknown'}`,
    `- **URL**: ${paper.absUrl}`,
    '',
    `## Highlights (${sorted.length})`,
    '',
  ];
  for (const h of sorted) {
    const label = HIGHLIGHT_PALETTE[h.color]?.label || 'Yellow';
    lines.push(`- **[Page ${h.page} · ${label}]** "${h.quote}"`);
    if (h.note.trim()) {
      lines.push(`  - *Note:* ${h.note.trim()}`);
    }
  }
  return lines.join('\n');
}
