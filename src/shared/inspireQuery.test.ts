import assert from 'node:assert/strict';
import test from 'node:test';
import {
  buildInspireAuthorClause,
  buildInspireJobsUrl,
  buildInspireLiteratureUrl,
} from './inspireQuery.ts';

test('buildInspireJobsUrl uses INSPIRE Jobs dedicated query params', () => {
  const url = buildInspireJobsUrl({
    query: 'lattice',
    status: 'open',
    rank: 'POSTDOC',
    region: 'Europe',
    category: 'hep-th',
    size: 15,
  });
  const parsed = new URL(url);
  assert.equal(parsed.pathname, '/api/jobs');
  assert.equal(parsed.searchParams.get('q'), 'lattice');
  assert.equal(parsed.searchParams.get('status'), 'open');
  assert.equal(parsed.searchParams.get('rank'), 'POSTDOC');
  assert.equal(parsed.searchParams.get('region'), 'Europe');
  assert.equal(parsed.searchParams.get('field_of_interest'), 'hep-th');
  assert.equal(parsed.searchParams.get('size'), '15');
  assert.equal(parsed.searchParams.get('sort'), null);
});

test('buildInspireLiteratureUrl formats author, doc_type, and cited range accurately', () => {
  assert.equal(buildInspireAuthorClause('Maldacena, Juan Martin'), 'a Juan Martin Maldacena');
  assert.equal(buildInspireAuthorClause('authors.recid:1001'), 'authors.recid:1001');

  const url = buildInspireLiteratureUrl({
    query: 'Maldacena, Juan Martin',
    field: 'author',
    documentType: 'article',
    subject: 'Theory-HEP',
    yearFrom: '1997',
    yearTo: '2026',
    minCitations: 100,
    sortBy: 'mostcited',
    size: 20,
  });
  const parsed = new URL(url);
  assert.equal(parsed.searchParams.get('doc_type'), 'article');
  assert.equal(parsed.searchParams.get('subject'), 'Theory-HEP');
  assert.equal(parsed.searchParams.get('sort'), 'mostcited');
  const q = parsed.searchParams.get('q') || '';
  assert.match(q, /a Juan Martin Maldacena/);
  assert.match(q, /de 1997->2026/);
  assert.match(q, /cited 100->9999999/);
});
