import { useState, type FormEvent } from 'react';
import { FilePlus2, Loader2, X } from 'lucide-react';
import { fetchPaperById } from '../client/api';
import type { ArxivPaper } from '../shared/types';

interface AddByIdModalProps {
  open: boolean;
  onClose: () => void;
  onPaperLoaded: (paper: ArxivPaper, andSave: boolean) => Promise<void>;
}

export function AddByIdModal({ open, onClose, onPaperLoaded }: AddByIdModalProps) {
  const [rawId, setRawId] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (!open) return null;

  const submit = async (andSave: boolean, e?: FormEvent) => {
    e?.preventDefault();
    const trimmed = rawId.trim();
    if (!trimmed) {
      setError('Enter an arXiv ID or URL (e.g. 1706.03762 or hep-th/9711200).');
      return;
    }
    setLoading(true);
    setError(null);
    try {
      const paper = await fetchPaperById(trimmed);
      await onPaperLoaded(paper, andSave);
      setRawId('');
      onClose();
    } catch (err: unknown) {
      setError((err as Error).message || 'Could not resolve arXiv paper.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Open arXiv Paper by ID"
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/50 p-4 backdrop-blur-xs"
    >
      <div className="w-full max-w-md rounded-xl border border-slate-200 bg-white p-5 shadow-xl">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <FilePlus2 className="h-4 w-4 text-blue-600" aria-hidden="true" />
            <h2 className="text-sm font-semibold text-slate-900">Open arXiv Paper by ID or URL</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close dialog"
            className="rounded-md p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-700"
          >
            <X className="h-4 w-4" aria-hidden="true" />
          </button>
        </div>

        <form onSubmit={(e) => void submit(false, e)} className="mt-4 space-y-3">
          <div>
            <label htmlFor="axl-open-id-input" className="block text-xs font-medium text-slate-700">
              arXiv Identifier or Link
            </label>
            <input
              id="axl-open-id-input"
              type="text"
              autoFocus
              value={rawId}
              onChange={(e) => setRawId(e.target.value)}
              placeholder="e.g. 2401.12345, hep-th/9711200, https://arxiv.org/abs/1706.03762"
              className="mt-1.5 w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
            />
          </div>

          {error && (
            <p className="rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-800">
              {error}
            </p>
          )}

          <div className="flex items-center justify-end gap-2 pt-1">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg border border-slate-200 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={loading}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-semibold text-slate-800 hover:bg-slate-50 disabled:opacity-50"
            >
              {loading && <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />}
              <span>Open in Reader</span>
            </button>
            <button
              type="button"
              disabled={loading}
              onClick={() => void submit(true)}
              className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
            >
              {loading && <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />}
              <span>Fetch &amp; Save</span>
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
