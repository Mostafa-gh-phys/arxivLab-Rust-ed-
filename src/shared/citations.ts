import type { ArxivPaper } from './types';

function cleanBibtexValue(value: string): string {
  return value.replace(/[{}]/g, '').replace(/\s+/g, ' ').trim();
}

export function buildBibtexKey(paper: ArxivPaper): string {
  if (paper.texkey) return paper.texkey;
  const firstAuthor = paper.authors[0] || 'Author';
  const lastWord = firstAuthor.trim().split(/\s+/).pop() || 'Paper';
  const surname = lastWord.replace(/[^A-Za-z0-9]/g, '') || 'Paper';
  const year = paper.published.slice(0, 4) || '2026';
  const suffix = paper.id.replace(/[^A-Za-z0-9]/g, '').slice(-5) || '0001';
  return `${surname}:${year}${suffix}`;
}

export function paperToBibtex(paper: ArxivPaper): string {
  const key = buildBibtexKey(paper);
  const authors = paper.authors.length ? paper.authors.join(' and ') : 'Unknown';
  const year = paper.published.slice(0, 4) || '2026';
  const month = paper.published.slice(5, 7);
  const isInspireOnly = paper.id.startsWith('inspire:');

  const lines = [
    `@article{${key},`,
    `  author = {${cleanBibtexValue(authors)}},`,
    `  title = {${cleanBibtexValue(paper.title)}},`,
    `  year = {${year}},`,
  ];
  if (month && /^\d{2}$/.test(month)) {
    lines.push(`  month = {${month}},`);
  }
  if (!isInspireOnly) {
    lines.push(`  eprint = {${paper.id}},`);
    lines.push(`  archivePrefix = {arXiv},`);
    lines.push(`  primaryClass = {${paper.primaryCategory}},`);
  }
  if (paper.doi) {
    lines.push(`  doi = {${paper.doi}},`);
  }
  if (paper.journalRef) {
    lines.push(`  journal = {${cleanBibtexValue(paper.journalRef)}},`);
  }
  lines.push(`  url = {${paper.absUrl}}`);
  lines.push('}');
  return lines.join('\n');
}

export function paperToRis(paper: ArxivPaper): string {
  const isInspireOnly = paper.id.startsWith('inspire:');
  const lines = [
    'TY  - JOUR',
    `TI  - ${paper.title.replace(/\s+/g, ' ').trim()}`,
    ...paper.authors.map((a) => `AU  - ${a}`),
    `PY  - ${paper.published.slice(0, 4) || '2026'}`,
    `DA  - ${paper.published.slice(0, 10).replace(/-/g, '/')}/`,
    `AB  - ${paper.abstract.replace(/\s+/g, ' ').trim()}`,
    `UR  - ${paper.absUrl}`,
    `L1  - ${paper.pdfUrl}`,
  ];
  if (paper.doi) {
    lines.push(`DO  - ${paper.doi}`);
  }
  if (!isInspireOnly) {
    lines.push(`AN  - arXiv:${paper.id}`);
  }
  for (const cat of paper.categories) {
    lines.push(`KW  - ${cat}`);
  }
  lines.push('ER  - ');
  return lines.join('\n');
}
