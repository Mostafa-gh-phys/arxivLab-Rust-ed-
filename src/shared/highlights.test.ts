import assert from 'node:assert/strict';
import test from 'node:test';
import {
  formatHighlightsMarkdown,
  normalizeClientRects,
  normalizeDragBox,
  sortHighlightsByReadingOrder,
} from './highlights.ts';
import type { ArxivPaper, PdfHighlight } from './types.ts';

test('normalizeClientRects merges adjacent line boxes cleanly', () => {
  const rects = normalizeClientRects(
    [
      { left: 100, top: 200, width: 80, height: 14 },
      { left: 182, top: 200, width: 70, height: 14 },
    ],
    { left: 0, top: 0, width: 1000, height: 1000 }
  );
  assert.equal(rects.length, 1);
  assert.ok(Math.abs(rects[0].x - 0.1) < 1e-6);
  assert.ok(Math.abs(rects[0].width - 0.152) < 1e-6);
});

test('normalizeDragBox rejects tiny accidental clicks', () => {
  const tiny = normalizeDragBox(
    { x: 50, y: 50 },
    { x: 54, y: 54 },
    { left: 0, top: 0, width: 1000, height: 1000 }
  );
  assert.equal(tiny, null);

  const valid = normalizeDragBox(
    { x: 100, y: 200 },
    { x: 350, y: 320 },
    { left: 0, top: 0, width: 1000, height: 1000 }
  );
  assert.ok(valid);
  assert.ok(Math.abs(valid.width - 0.25) < 1e-6);
});

test('sortHighlightsByReadingOrder and formatHighlightsMarkdown order by page and vertical offset', () => {
  const sample: PdfHighlight[] = [
    {
      id: 'b',
      page: 3,
      color: 'sky',
      kind: 'text',
      rects: [{ x: 0.1, y: 0.2, width: 0.3, height: 0.02 }],
      quote: 'Later page quote',
      note: 'Check equation 4',
      createdAt: '2026-01-01T00:00:00Z',
    },
    {
      id: 'a',
      page: 1,
      color: 'amber',
      kind: 'text',
      rects: [{ x: 0.1, y: 0.5, width: 0.4, height: 0.02 }],
      quote: 'First page quote',
      note: '',
      createdAt: '2026-01-01T00:00:00Z',
    },
  ];
  const sorted = sortHighlightsByReadingOrder(sample);
  assert.equal(sorted[0].id, 'a');

  const paper: ArxivPaper = {
    id: '2401.00001',
    versionedId: '2401.00001v1',
    title: 'Sample Paper',
    authors: ['Alice Example'],
    abstract: 'Abstract',
    primaryCategory: 'hep-th',
    categories: ['hep-th'],
    published: '2024-01-01',
    updated: '2024-01-01',
    pdfUrl: 'https://arxiv.org/pdf/2401.00001',
    absUrl: 'https://arxiv.org/abs/2401.00001',
    htmlUrl: 'https://arxiv.org/html/2401.00001v1',
  };
  const md = formatHighlightsMarkdown(paper, sample);
  assert.match(md, /\[Page 1 · Yellow\]/);
  assert.match(md, /\*Note:\* Check equation 4/);
});
