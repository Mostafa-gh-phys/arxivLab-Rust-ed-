export interface ArxivCategoryOption {
  code: string;
  label: string;
}

export const ARXIV_CATEGORIES: ArxivCategoryOption[] = [
  { code: 'hep-th', label: 'High Energy Physics - Theory' },
  { code: 'hep-ph', label: 'High Energy Physics - Phenomenology' },
  { code: 'hep-ex', label: 'High Energy Physics - Experiment' },
  { code: 'hep-lat', label: 'High Energy Physics - Lattice' },
  { code: 'gr-qc', label: 'General Relativity & Quantum Cosmology' },
  { code: 'astro-ph', label: 'Astrophysics' },
  { code: 'quant-ph', label: 'Quantum Physics' },
  { code: 'cond-mat', label: 'Condensed Matter' },
  { code: 'math-ph', label: 'Mathematical Physics' },
  { code: 'nucl-th', label: 'Nuclear Theory' },
  { code: 'cs.LG', label: 'Machine Learning' },
  { code: 'cs.AI', label: 'Artificial Intelligence' },
  { code: 'cs.CL', label: 'Computation and Language' },
  { code: 'stat.ML', label: 'Statistics - Machine Learning' },
];

export const INSPIRE_DOC_TYPES = [
  { value: '', label: 'All Types' },
  { value: 'article', label: 'Journal Article' },
  { value: 'book', label: 'Book' },
  { value: 'thesis', label: 'Thesis' },
  { value: 'proceedings', label: 'Proceedings' },
  { value: 'conference paper', label: 'Conference Paper' },
  { value: 'review', label: 'Review' },
  { value: 'lectures', label: 'Lectures' },
];

export const INSPIRE_SUBJECTS = [
  { value: '', label: 'All Subjects' },
  { value: 'Theory-HEP', label: 'Theory-HEP' },
  { value: 'Phenomenology-HEP', label: 'Phenomenology-HEP' },
  { value: 'Experiment-HEP', label: 'Experiment-HEP' },
  { value: 'Lattice', label: 'Lattice' },
  { value: 'Gravitation and Cosmology', label: 'Gravitation & Cosmology' },
  { value: 'Astrophysics', label: 'Astrophysics' },
  { value: 'Math and Math Physics', label: 'Math & Math Physics' },
  { value: 'Computing', label: 'Computing' },
  { value: 'Instrumentation', label: 'Instrumentation' },
];

export const INSPIRE_JOB_RANKS = [
  { value: '', label: 'All Ranks' },
  { value: 'POSTDOC', label: 'Postdoc' },
  { value: 'PHD', label: 'PhD' },
  { value: 'JUNIOR', label: 'Junior Faculty' },
  { value: 'SENIOR', label: 'Senior Faculty' },
  { value: 'STAFF', label: 'Research Staff' },
  { value: 'VISITOR', label: 'Visitor' },
];

export const INSPIRE_JOB_REGIONS = [
  { value: '', label: 'All Regions' },
  { value: 'North America', label: 'North America' },
  { value: 'Europe', label: 'Europe' },
  { value: 'Asia', label: 'Asia' },
  { value: 'South America', label: 'South America' },
  { value: 'Middle East', label: 'Middle East' },
  { value: 'Africa', label: 'Africa' },
  { value: 'Australasia', label: 'Australasia' },
];

export const INSPIRE_JOB_CATEGORIES = [
  { value: '', label: 'All Physics Areas' },
  { value: 'hep-th', label: 'hep-th' },
  { value: 'hep-ph', label: 'hep-ph' },
  { value: 'hep-ex', label: 'hep-ex' },
  { value: 'hep-lat', label: 'hep-lat' },
  { value: 'gr-qc', label: 'gr-qc' },
  { value: 'astro-ph', label: 'astro-ph' },
  { value: 'nucl-th', label: 'nucl-th' },
  { value: 'quant-ph', label: 'quant-ph' },
  { value: 'cond-mat', label: 'cond-mat' },
  { value: 'physics.ins-det', label: 'Instrumentation' },
  { value: 'physics.comp-ph', label: 'Computing' },
];

export const DNS_PRESETS = [
  { value: 'system', label: 'System Default DNS', servers: [] as string[] },
  { value: 'cloudflare', label: 'Cloudflare (1.1.1.1)', servers: ['1.1.1.1', '1.0.0.1'] },
  { value: 'google', label: 'Google (8.8.8.8)', servers: ['8.8.8.8', '8.8.4.4'] },
  { value: 'quad9', label: 'Quad9 (9.9.9.9)', servers: ['9.9.9.9', '149.112.112.112'] },
  { value: 'opendns', label: 'OpenDNS (208.67.222.222)', servers: ['208.67.222.222', '208.67.220.220'] },
  { value: 'custom', label: 'Custom DNS Servers', servers: [] as string[] },
] as const;
