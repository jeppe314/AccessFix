import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { api } from '../api/client';

export function AdminPage() {
  const [email, setEmail] = useState('admin@accessfix.dev');
  const [tab, setTab] = useState<'scans' | 'users' | 'errors'>('scans');

  const { data: scans } = useQuery({
    queryKey: ['admin-scans', email],
    queryFn: () => api.listAdminScans(email),
    enabled: tab === 'scans',
  });

  const { data: users } = useQuery({
    queryKey: ['admin-users', email],
    queryFn: () => api.listAdminUsers(email),
    enabled: tab === 'users',
  });

  const { data: errors } = useQuery({
    queryKey: ['admin-errors', email],
    queryFn: () => api.listAdminErrors(email),
    enabled: tab === 'errors',
  });

  return (
    <div className="max-w-5xl mx-auto px-4 py-12">
      <h1 className="text-3xl font-bold mb-2">Admin Dashboard</h1>
      <p className="text-slate-600 mb-6">Internal overview of scans, users, and errors.</p>

      <div className="flex gap-3 mb-6">
        <input
          type="email"
          value={email}
          onChange={(e) => setEmail(e.target.value)}
          className="px-4 py-2 border rounded-lg"
          placeholder="Admin email"
        />
      </div>

      <div className="flex gap-2 mb-6 border-b">
        {(['scans', 'users', 'errors'] as const).map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className={`px-4 py-2 text-sm font-medium capitalize border-b-2 -mb-px ${
              tab === t ? 'border-brand-600 text-brand-600' : 'border-transparent text-slate-500'
            }`}
          >
            {t}
          </button>
        ))}
      </div>

      {tab === 'scans' && scans && (
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b text-left text-slate-500">
                <th className="py-2 pr-4">URL</th>
                <th className="py-2 pr-4">Email</th>
                <th className="py-2 pr-4">Status</th>
                <th className="py-2 pr-4">Score</th>
                <th className="py-2">Paid</th>
              </tr>
            </thead>
            <tbody>
              {scans.map((s) => (
                <tr key={s.id} className="border-b border-slate-100">
                  <td className="py-2 pr-4 max-w-xs truncate">{s.url}</td>
                  <td className="py-2 pr-4">{s.email}</td>
                  <td className="py-2 pr-4 capitalize">{s.status}</td>
                  <td className="py-2 pr-4">{s.score ?? '—'}</td>
                  <td className="py-2">{s.paid ? 'Yes' : 'No'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {tab === 'users' && users && (
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b text-left text-slate-500">
                <th className="py-2 pr-4">Email</th>
                <th className="py-2 pr-4">Admin</th>
                <th className="py-2">Created</th>
              </tr>
            </thead>
            <tbody>
              {users.map((u) => (
                <tr key={u.id} className="border-b border-slate-100">
                  <td className="py-2 pr-4">{u.email}</td>
                  <td className="py-2 pr-4">{u.is_admin ? 'Yes' : 'No'}</td>
                  <td className="py-2">{new Date(u.created_at).toLocaleDateString()}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {tab === 'errors' && errors && (
        <div className="space-y-3">
          {errors.length === 0 && <p className="text-slate-500">No failed scans.</p>}
          {errors.map((s) => (
            <div key={s.id} className="bg-red-50 border border-red-200 rounded-lg p-4 text-sm">
              <p className="font-medium text-red-900">{s.url}</p>
              <p className="text-red-700 mt-1">{s.error_message}</p>
              <p className="text-red-500 text-xs mt-2">{s.email} · {new Date(s.created_at).toLocaleString()}</p>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
