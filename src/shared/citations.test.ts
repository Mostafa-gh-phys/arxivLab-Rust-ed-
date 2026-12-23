import assert from 'node:assert/strict';
import test from 'node:test';
import { paperToBibtex, paperToRis } from './citations.ts';
import type { ArxivPaper } from './types.ts';

const basePaper: ArxivPaper = {
  id: '2401.12345',
  versionedId: '2401.12345v1',
  title: 'Holographic Complexity and Wormholes',
  authors: ['Juan Maldacena', 'Edward Witten'],
  abstract: 'A concise study.',
  primaryCategory: 'hep-th',
  categories: ['hep-th', 'gr-qc'],
  published: '2024-01-22T00:00:00Z',
  updated: '2024-01-23T00:00:00Z',
  pdfUrl: 'https://arxiv.org/pdf/2401.12345',
  absUrl: 'https://arxiv.org/abs/2401.12345',
  htmlUrl: 'https://arxiv.org/html/2401.12345v1',
  texkey: 'Maldacena:2024xyz',
};

test('paperToBibtex uses texkey and formats arXiv fields', () => {
  const bib = paperToBibtex(basePaper);
  assert.match(bib, /@article\{Maldacena:2024xyz,/);
  assert.match(bib, /eprint = \{2401\.12345\}/);
  assert.match(bib, /primaryClass = \{hep-th\}/);
});

test('paperToRis outputs valid RIS tags', () => {
  const ris = paperToRis(basePaper);
  assert.match(ris, /^TY  - JOUR/m);
  assert.match(ris, /^AN  - arXiv:2401\.12345/m);
  assert.match(ris, /^ER  - /m);
});
