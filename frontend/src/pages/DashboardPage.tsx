import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { ExternalLink } from 'lucide-react';
import { api } from '../api/client';
import { getStoredEmail, setStoredEmail, scoreColor } from '../lib/utils';

export function DashboardPage() {
  const [email, setEmail] = useState(getStoredEmail());
  const [inputEmail, setInputEmail] = useState(email);

  const { data: scans, isLoading, refetch } = useQuery({
    queryKey: ['dashboard', email],
    queryFn: () => api.listScans(email),
    enabled: !!email,
  });

  const handleLoad = (e: React.FormEvent) => {
    e.preventDefault();
    setStoredEmail(inputEmail);
    setEmail(inputEmail);
    refetch();
  };

  return (
    <div className="max-w-4xl mx-auto px-4 py-12">
      <h1 className="text-3xl font-bold mb-2">Dashboard</h1>
      <p className="text-slate-600 mb-8">View your past scans and reports.</p>

      <form onSubmit={handleLoad} className="flex gap-3 mb-8 max-w-md">
        <input
          type="email"
          required
          placeholder="your@email.com"
          value={inputEmail}
          onChange={(e) => setInputEmail(e.target.value)}
          className="flex-1 px-4 py-2 border rounded-lg"
        />
        <button type="submit" className="bg-brand-600 text-white px-4 py-2 rounded-lg hover:bg-brand-700">
          Load
        </button>
      </form>

      {isLoading && <p className="text-slate-500">Loading scans...</p>}

      {scans && scans.length === 0 && (
        <p className="text-slate-500">No scans found for this email.</p>
      )}

      {scans && scans.length > 0 && (
        <div className="space-y-3">
          {scans.map((scan) => (
            <div key={scan.id} className="bg-white rounded-xl border p-4 flex items-center justify-between gap-4">
              <div className="min-w-0">
                <p className="font-medium truncate">{scan.url}</p>
                <p className="text-sm text-slate-500 mt-1">
                  {new Date(scan.created_at).toLocaleDateString()} ·{' '}
                  <span className="capitalize">{scan.status}</span>
                  {scan.score != null && (
                    <span className={`ml-2 font-medium ${scoreColor(scan.score)}`}>
                      Score: {scan.score}
                    </span>
                  )}
                </p>
              </div>
              <Link
                to={scan.status === 'completed' ? `/scans/${scan.id}/report` : `/scans/${scan.id}/progress`}
                className="flex items-center gap-1 text-sm text-brand-600 hover:text-brand-700 shrink-0"
              >
                View <ExternalLink className="w-4 h-4" />
              </Link>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
