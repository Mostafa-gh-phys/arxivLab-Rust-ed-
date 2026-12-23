import type {
  InspireJobsParams,
  InspireLiteratureParams,
  InspireSearchField,
} from './types';

export function formatInspireAuthorName(raw: string): string {
  const trimmed = raw.trim();
  const commaIdx = trimmed.indexOf(',');
  if (commaIdx !== -1) {
    const last = trimmed.slice(0, commaIdx).trim();
    const first = trimmed.slice(commaIdx + 1).trim();
    if (first) return `${first} ${last}`;
  }
  return trimmed;
}

export function buildInspireAuthorClause(rawAuthor: string): string {
  const clean = rawAuthor.replace(/"/g, '').replace(/\s+/g, ' ').trim();
  if (!clean) return '';
  const lower = clean.toLowerCase();
  const recidMatch = lower.match(/^(?:authors?\.recid|recid):(\d+)/);
  if (recidMatch) {
    return `authors.recid:${recidMatch[1]}`;
  }
  let normalized = clean;
  const commaIdx = clean.indexOf(',');
  if (commaIdx !== -1) {
    const last = clean.slice(0, commaIdx).trim();
    const first = clean.slice(commaIdx + 1).trim();
    normalized = first ? `${first} ${last}` : last;
  }
  const tokens = normalized
    .split(/\s+/)
    .map((t) => t.replace(/\.+$/, '').trim())
    .filter(Boolean);
  if (tokens.length <= 1) {
    return `a ${tokens[0] || normalized}`;
  }
  const meaningful = tokens.filter((t, idx) => idx === tokens.length - 1 || t.length > 1);
  if (meaningful.length >= 2) {
    return `a ${meaningful.join(' ')}`;
  }
  return `a ${tokens.join(' ')}`;
}

export function buildInspireLiteratureUrl(params: InspireLiteratureParams): string {
  const url = new URL('https://inspirehep.net/api/literature');
  const clauses: string[] = [];
  const q = (params.query || '').trim();
  const field: InspireSearchField = params.field || 'all';

  if (q) {
    const qLower = q.toLowerCase();
    const hasExplicit = [
      'find ',
      'a ',
      't ',
      'author:',
      'authors.recid:',
      'title:',
      'eprint:',
      'arxiv:',
      'cn:',
      'citcount:',
      'date:',
    ].some((p) => qLower.startsWith(p));

    if (hasExplicit || field === 'all') {
      clauses.push(q);
    } else {
      const cleaned = q.replace(/"/g, '');
      if (field === 'title') clauses.push(`t "${cleaned}"`);
      else if (field === 'author') {
        const ac = buildInspireAuthorClause(q);
        if (ac) clauses.push(ac);
      } else if (field === 'abstract') clauses.push(`abs "${cleaned}"`);
      else if (field === 'eprint') {
        clauses.push(`eprint ${q.replace(/^arxiv:/i, '').trim()}`);
      } else if (field === 'collaboration') clauses.push(`cn "${cleaned}"`);
    }
  }

  const fy = (params.yearFrom || '').trim();
  const ty = (params.yearTo || '').trim();
  const isYear = (y: string) => /^\d{4}$/.test(y);
  if (isYear(fy) && isYear(ty)) clauses.push(`de ${fy}->${ty}`);
  else if (isYear(fy)) clauses.push(`de >= ${fy}`);
  else if (isYear(ty)) clauses.push(`de <= ${ty}`);

  if (Number(params.minCitations) > 0) {
    clauses.push(`cited ${Number(params.minCitations)}->9999999`);
  }

  const finalQ = clauses.length ? clauses.join(' and ') : 'de >= 2024';
  const size = Math.min(250, Math.max(1, Number(params.size) || 15));

  if (params.documentType?.trim()) url.searchParams.set('doc_type', params.documentType.trim());
  if (params.subject?.trim()) url.searchParams.set('subject', params.subject.trim());
  url.searchParams.set('q', finalQ);
  if (params.sortBy && params.sortBy !== 'bestmatch') {
    url.searchParams.set('sort', params.sortBy);
  }
  url.searchParams.set('size', String(size));
  return url.toString();
}

export function buildInspireJobsUrl(params: InspireJobsParams): string {
  const url = new URL('https://inspirehep.net/api/jobs');
  const size = Math.min(250, Math.max(1, Number(params.size) || 15));

  if (params.query?.trim()) url.searchParams.set('q', params.query.trim());
  if (params.status && params.status !== 'all') url.searchParams.set('status', params.status);
  if (params.rank?.trim()) url.searchParams.set('rank', params.rank.trim());
  if (params.region?.trim()) url.searchParams.set('region', params.region.trim());
  if (params.category?.trim()) url.searchParams.set('field_of_interest', params.category.trim());
  url.searchParams.set('size', String(size));

  return url.toString();
}
