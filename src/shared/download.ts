import type { ArxivPaper } from './types';
import { isTauriRuntime, savePaperPdfToDisk } from '../client/api';

export function buildSafePdfDownloadFilename(paperId: string, title?: string): string {
  const cleanId = paperId
    .replace(/^arXiv:/i, '')
    .replace(/[/:\\]+/g, '_')
    .trim();
  const slug = (title || '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 48);
  return slug ? `${cleanId}_${slug}.pdf` : `${cleanId}.pdf`;
}

export function buildPdfEndpointUrl(
  paper: Pick<ArxivPaper, 'id' | 'pdfUrl'>,
  opts: { view?: boolean; save?: boolean } = {}
): string {
  const params = new URLSearchParams();
  params.set('id', paper.id);
  if (paper.pdfUrl) {
    params.set('pdfUrl', paper.pdfUrl);
  }
  if (opts.view) params.set('view', '1');
  if (opts.save) params.set('save', '1');
  return `/api/arxiv/pdf?${params.toString()}`;
}

export async function triggerPaperPdfDownload(
  paper: ArxivPaper
): Promise<{ fileName: string; message: string }> {
  const fileName = buildSafePdfDownloadFilename(paper.id, paper.title);
  if (isTauriRuntime()) {
    const msg = await savePaperPdfToDisk(paper.id, paper.title);
    return { fileName, message: msg };
  }
  const url = buildPdfEndpointUrl(paper, { save: true });
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`PDF download returned HTTP ${res.status}`);
  }
  const blob = await res.blob();
  const objectUrl = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = objectUrl;
  link.download = fileName;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(objectUrl), 1500);
  return { fileName, message: `Downloaded ${fileName}` };
}
