import { Copy, Check, Lock } from 'lucide-react';
import { useState } from 'react';
import { formatPrice } from '../lib/utils';
import type { ScanType } from '../types';

interface Props {
  locked: boolean;
  scanId: string;
  onCheckout: (scanType: ScanType) => void;
  loading?: boolean;
}

export function PaywallCard({ locked, onCheckout, loading }: Props) {
  const [copied, setCopied] = useState(false);

  if (!locked) return null;

  const handleCopy = () => {
    navigator.clipboard.writeText(window.location.href);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="bg-gradient-to-br from-brand-600 to-brand-800 rounded-2xl p-8 text-white">
      <div className="flex items-center gap-3 mb-4">
        <Lock className="w-6 h-6" />
        <h3 className="text-xl font-semibold">Unlock full report</h3>
      </div>
      <p className="text-brand-100 mb-6 leading-relaxed">
        Get all issues, screenshots, WCAG references, developer fix tasks, Cursor-ready prompts,
        and Markdown/PDF export.
      </p>
      <div className="grid sm:grid-cols-3 gap-3 mb-6">
        <button
          onClick={() => onCheckout('single_page')}
          disabled={loading}
          className="bg-white/10 hover:bg-white/20 border border-white/20 rounded-lg p-4 text-left transition disabled:opacity-50"
        >
          <div className="font-semibold">Single page</div>
          <div className="text-brand-200 text-sm">{formatPrice(399)}</div>
        </button>
        <button
          onClick={() => onCheckout('small_site')}
          disabled={loading}
          className="bg-white hover:bg-brand-50 text-brand-800 rounded-lg p-4 text-left transition disabled:opacity-50 ring-2 ring-white"
        >
          <div className="font-semibold">5 pages</div>
          <div className="text-brand-600 text-sm">{formatPrice(1499)}</div>
          <div className="text-xs text-brand-500 mt-1">Most popular</div>
        </button>
        <button
          onClick={() => onCheckout('pro')}
          disabled={loading}
          className="bg-white/10 hover:bg-white/20 border border-white/20 rounded-lg p-4 text-left transition disabled:opacity-50"
        >
          <div className="font-semibold">25 pages</div>
          <div className="text-brand-200 text-sm">{formatPrice(4499)}</div>
        </button>
      </div>
      <button
        onClick={handleCopy}
        className="flex items-center gap-2 text-sm text-brand-200 hover:text-white transition"
      >
        {copied ? <Check className="w-4 h-4" /> : <Copy className="w-4 h-4" />}
        Copy report link
      </button>
    </div>
  );
}

export function CursorPromptBox({ prompt, ruleId }: { prompt: string; ruleId: string }) {
  const [copied, setCopied] = useState(false);

  const copy = () => {
    navigator.clipboard.writeText(prompt);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="bg-slate-900 rounded-xl overflow-hidden">
      <div className="flex items-center justify-between px-4 py-2 bg-slate-800">
        <span className="text-slate-300 text-sm font-mono">{ruleId}</span>
        <button
          onClick={copy}
          className="flex items-center gap-1 text-xs text-slate-400 hover:text-white transition"
        >
          {copied ? <Check className="w-3 h-3" /> : <Copy className="w-3 h-3" />}
          {copied ? 'Copied!' : 'Copy prompt'}
        </button>
      </div>
      <pre className="p-4 text-sm text-slate-300 whitespace-pre-wrap overflow-x-auto max-h-64 overflow-y-auto">
        {prompt}
      </pre>
    </div>
  );
}

export function ExportDropdown({ scanId, locked }: { scanId: string; locked: boolean }) {
  if (locked) return null;

  const exports = [
    { label: 'Markdown', format: 'markdown' as const },
    { label: 'PDF', format: 'pdf' as const },
    { label: 'Cursor prompts', format: 'cursor' as const },
  ];

  return (
    <div className="flex flex-wrap gap-2">
      {exports.map(({ label, format }) => (
        <a
          key={format}
          href={`/api/scans/${scanId}/export/${format}`}
          download
          className="px-4 py-2 text-sm border border-slate-300 rounded-lg hover:bg-slate-50 transition"
        >
          Export {label}
        </a>
      ))}
    </div>
  );
}
