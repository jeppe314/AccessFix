import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Loader2, Search } from 'lucide-react';
import { api } from '../api/client';
import { setStoredEmail } from '../lib/utils';
import type { ScanType } from '../types';

interface Props {
  defaultScanType?: ScanType;
  compact?: boolean;
}

export function UrlScanForm({ defaultScanType = 'preview', compact = false }: Props) {
  const [url, setUrl] = useState('');
  const [email, setEmail] = useState('');
  const [scanType, setScanType] = useState<ScanType>(defaultScanType);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const navigate = useNavigate();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      setStoredEmail(email);
      const { scan } = await api.createScan(url, email, scanType);
      navigate(`/scans/${scan.id}/progress`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create scan');
    } finally {
      setLoading(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className={`space-y-4 ${compact ? '' : 'max-w-xl'}`}>
      <div>
        <label htmlFor="url" className="block text-sm font-medium text-slate-700 mb-1">
          Website URL
        </label>
        <input
          id="url"
          type="url"
          required
          placeholder="https://example.com"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          className="w-full px-4 py-3 rounded-lg border border-slate-300 focus:ring-2 focus:ring-brand-500 focus:border-brand-500 outline-none"
        />
      </div>
      <div>
        <label htmlFor="email" className="block text-sm font-medium text-slate-700 mb-1">
          Email
        </label>
        <input
          id="email"
          type="email"
          required
          placeholder="you@company.com"
          value={email}
          onChange={(e) => setEmail(e.target.value)}
          className="w-full px-4 py-3 rounded-lg border border-slate-300 focus:ring-2 focus:ring-brand-500 focus:border-brand-500 outline-none"
        />
      </div>
      {!compact && (
        <div>
          <label htmlFor="scanType" className="block text-sm font-medium text-slate-700 mb-1">
            Scan type
          </label>
          <select
            id="scanType"
            value={scanType}
            onChange={(e) => setScanType(e.target.value as ScanType)}
            className="w-full px-4 py-3 rounded-lg border border-slate-300 focus:ring-2 focus:ring-brand-500 outline-none"
          >
            <option value="preview">Free preview (1 page)</option>
            <option value="single_page">Single page full report</option>
            <option value="small_site">Small site (5 pages)</option>
            <option value="pro">Pro (25 pages)</option>
          </select>
        </div>
      )}
      {error && <p className="text-red-600 text-sm">{error}</p>}
      <button
        type="submit"
        disabled={loading}
        className="w-full flex items-center justify-center gap-2 bg-brand-600 text-white px-6 py-3 rounded-lg font-medium hover:bg-brand-700 disabled:opacity-50 transition"
      >
        {loading ? <Loader2 className="w-5 h-5 animate-spin" /> : <Search className="w-5 h-5" />}
        {loading ? 'Starting scan...' : 'Scan website'}
      </button>
    </form>
  );
}
