import { useEffect } from 'react';
import { useParams, useNavigate, Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { CheckCircle, Circle, Loader2, XCircle } from 'lucide-react';
import { api } from '../api/client';
import type { ScanStatus } from '../types';

const STEPS: { status: ScanStatus[]; label: string }[] = [
  { status: ['queued', 'pending'], label: 'Queued' },
  { status: ['crawling'], label: 'Discovering pages' },
  { status: ['scanning'], label: 'Running accessibility checks' },
  { status: ['enriching'], label: 'Generating AI report' },
  { status: ['completed'], label: 'Complete' },
];

export function ScanProgressPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();

  const { data: scan } = useQuery({
    queryKey: ['scan', id],
    queryFn: () => api.getScan(id!),
    enabled: !!id,
    refetchInterval: (query) => {
      const status = query.state.data?.status;
      return status === 'completed' || status === 'failed' ? false : 2000;
    },
  });

  const { data: events } = useQuery({
    queryKey: ['scan-events', id],
    queryFn: () => api.getScanEvents(id!),
    enabled: !!id,
    refetchInterval: scan?.status === 'completed' || scan?.status === 'failed' ? false : 2000,
  });

  useEffect(() => {
    if (scan?.status === 'completed') {
      const timer = setTimeout(() => navigate(`/scans/${id}/report`), 1500);
      return () => clearTimeout(timer);
    }
  }, [scan?.status, id, navigate]);

  if (!scan) {
    return (
      <div className="max-w-xl mx-auto px-4 py-20 text-center">
        <Loader2 className="w-8 h-8 animate-spin mx-auto text-brand-600" />
        <p className="mt-4 text-slate-500">Loading scan...</p>
      </div>
    );
  }

  const currentStepIndex = STEPS.findIndex((s) => s.status.includes(scan.status));
  const isFailed = scan.status === 'failed';

  return (
    <div className="max-w-xl mx-auto px-4 py-12">
      <h1 className="text-2xl font-bold mb-2">Scanning your site</h1>
      <p className="text-slate-600 mb-8 truncate">{scan.url}</p>

      {isFailed ? (
        <div className="bg-red-50 border border-red-200 rounded-xl p-6 flex items-start gap-3">
          <XCircle className="w-6 h-6 text-red-600 shrink-0" />
          <div>
            <h2 className="font-semibold text-red-900">Scan failed</h2>
            <p className="text-red-700 text-sm mt-1">{scan.error_message || 'An unknown error occurred'}</p>
            <Link to="/scan" className="text-sm text-red-600 underline mt-3 inline-block">Try again</Link>
          </div>
        </div>
      ) : (
        <>
          <div className="space-y-4 mb-8">
            {STEPS.map((step, i) => {
              const isComplete = i < currentStepIndex || scan.status === 'completed';
              const isCurrent = i === currentStepIndex;
              return (
                <div key={step.label} className="flex items-center gap-3">
                  {isComplete ? (
                    <CheckCircle className="w-5 h-5 text-emerald-600" />
                  ) : isCurrent ? (
                    <Loader2 className="w-5 h-5 text-brand-600 animate-spin" />
                  ) : (
                    <Circle className="w-5 h-5 text-slate-300" />
                  )}
                  <span className={isComplete || isCurrent ? 'text-slate-900' : 'text-slate-400'}>
                    {step.label}
                  </span>
                </div>
              );
            })}
          </div>

          {events && events.length > 0 && (
            <div className="bg-white rounded-xl border p-4">
              <h3 className="text-sm font-medium text-slate-700 mb-3">Activity log</h3>
              <ul className="space-y-2 max-h-48 overflow-y-auto">
                {events.slice().reverse().map((event) => (
                  <li key={event.id} className="text-xs text-slate-500">
                    <span className="text-slate-400">{new Date(event.created_at).toLocaleTimeString()}</span>
                    {' — '}
                    {event.message}
                  </li>
                ))}
              </ul>
            </div>
          )}

          {scan.status === 'completed' && (
            <p className="text-center text-sm text-brand-600 mt-6">Redirecting to report...</p>
          )}
        </>
      )}
    </div>
  );
}
