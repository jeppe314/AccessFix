import { useState } from 'react';
import { useParams, useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api } from '../api/client';
import { IssueCard, ScoreCard, SeverityBadge } from '../components/IssueCard';
import { PaywallCard, CursorPromptBox, ExportDropdown } from '../components/PaywallCard';
import type { IssueSeverity, ScanType } from '../types';

export function ReportPage() {
  const { id } = useParams<{ id: string }>();
  const [searchParams] = useSearchParams();
  const [checkoutLoading, setCheckoutLoading] = useState(false);
  const [filter, setFilter] = useState<IssueSeverity | 'all'>('all');

  const paymentSuccess = searchParams.get('payment') === 'success';

  const { data: report, isLoading, refetch } = useQuery({
    queryKey: ['report', id],
    queryFn: () => api.getReport(id!),
    enabled: !!id,
    refetchInterval: (query) => {
      const status = query.state.data?.scan.status;
      return status === 'completed' ? false : 3000;
    },
  });

  const handleCheckout = async (scanType: ScanType) => {
    setCheckoutLoading(true);
    try {
      const result = await api.createCheckout(id!, scanType);
      if (result.checkout_url) {
        window.location.href = result.checkout_url;
      } else {
        await refetch();
      }
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Checkout failed');
    } finally {
      setCheckoutLoading(false);
    }
  };

  if (isLoading || !report) {
    return <div className="max-w-4xl mx-auto px-4 py-12 text-center text-slate-500">Loading report...</div>;
  }

  const filteredIssues =
    filter === 'all' ? report.issues : report.issues.filter((i) => i.severity === filter);

  const lockedIssues = report.locked
    ? report.issues
    : report.issues;

  return (
    <div className="max-w-4xl mx-auto px-4 py-12">
      {paymentSuccess && (
        <div className="bg-emerald-50 border border-emerald-200 text-emerald-800 rounded-lg p-4 mb-6 text-sm">
          Payment successful! Your full report is now unlocked.
        </div>
      )}

      <div className="mb-8">
        <h1 className="text-3xl font-bold">Accessibility Report</h1>
        <p className="text-slate-600 mt-2 break-all">{report.scan.url}</p>
        <div className="flex flex-wrap gap-3 mt-3 text-sm text-slate-500">
          <span>{report.scan.pages_scanned} page{report.scan.pages_scanned !== 1 ? 's' : ''} scanned</span>
          <span>·</span>
          <span>{report.scan.issue_count} issues found</span>
          {report.scan.completed_at && (
            <>
              <span>·</span>
              <span>{new Date(report.scan.completed_at).toLocaleDateString()}</span>
            </>
          )}
        </div>
      </div>

      <div className="grid sm:grid-cols-2 gap-6 mb-8">
        {report.scan.score != null && <ScoreCard score={report.scan.score} />}
        <div className="grid grid-cols-2 gap-3">
          {report.severity_counts.map((sc) => (
            <SeverityBadge key={sc.severity} severity={sc.severity} count={sc.count} />
          ))}
        </div>
      </div>

      {report.locked && (
        <div className="mb-8">
          <PaywallCard
            locked={report.locked}
            scanId={id!}
            onCheckout={handleCheckout}
            loading={checkoutLoading}
          />
        </div>
      )}

      {!report.locked && (
        <div className="mb-8">
          <ExportDropdown scanId={id!} locked={false} />
        </div>
      )}

      {report.scan.executive_summary && (
        <section className="bg-white rounded-xl border p-6 mb-8">
          <h2 className="font-semibold text-lg mb-3">Executive summary</h2>
          <p className="text-slate-600 leading-relaxed">{report.scan.executive_summary}</p>
        </section>
      )}

      {report.top_priority.length > 0 && (
        <section className="mb-8">
          <h2 className="font-semibold text-lg mb-4">Top priority fixes</h2>
          <div className="space-y-4">
            {report.top_priority.map((issue) => (
              <IssueCard key={issue.id} issue={issue} />
            ))}
          </div>
        </section>
      )}

      <section className="mb-8">
        <div className="flex items-center justify-between mb-4">
          <h2 className="font-semibold text-lg">
            All issues {report.locked && report.preview_limit && `(showing ${report.preview_limit} of ${report.scan.issue_count})`}
          </h2>
          {!report.locked && (
            <select
              value={filter}
              onChange={(e) => setFilter(e.target.value as IssueSeverity | 'all')}
              className="text-sm border rounded-lg px-3 py-1"
            >
              <option value="all">All severities</option>
              <option value="critical">Critical</option>
              <option value="serious">Serious</option>
              <option value="moderate">Moderate</option>
              <option value="minor">Minor</option>
            </select>
          )}
        </div>
        <div className="space-y-4">
          {filteredIssues.map((issue) => (
            <IssueCard key={issue.id} issue={issue} />
          ))}
          {report.locked && report.scan.issue_count > (report.preview_limit || 3) && (
            <div className="relative">
              {[1, 2].map((n) => (
                <div key={n} className="mb-4 blur-sm pointer-events-none select-none opacity-50">
                  <IssueCard
                    issue={{
                      ...lockedIssues[0],
                      id: `locked-${n}`,
                      rule_id: '████████',
                      ai_summary: 'Unlock the full report to see all issues with fix instructions.',
                    }}
                    locked
                  />
                </div>
              ))}
            </div>
          )}
        </div>
      </section>

      {report.pages.length > 0 && (
        <section className="bg-white rounded-xl border p-6 mb-8">
          <h2 className="font-semibold text-lg mb-4">Pages scanned</h2>
          <ul className="space-y-3">
            {report.pages.map((page) => (
              <li key={page.id} className="flex items-center justify-between text-sm">
                <div>
                  <span className="font-medium">{page.title || page.url}</span>
                  <span className="text-slate-500 ml-2">{page.issue_count} issues</span>
                </div>
                {page.screenshot_url && (
                  <a href={page.screenshot_url} target="_blank" rel="noopener noreferrer" className="text-brand-600 hover:underline">
                    Screenshot
                  </a>
                )}
              </li>
            ))}
          </ul>
        </section>
      )}

      {!report.locked && report.developer_tasks.length > 0 && (
        <section className="bg-white rounded-xl border p-6 mb-8">
          <h2 className="font-semibold text-lg mb-4">Developer task list</h2>
          <ol className="space-y-3">
            {report.developer_tasks.map((task, i) => (
              <li key={task.id} className="text-sm border-b border-slate-100 pb-3 last:border-0">
                <span className="font-medium">{i + 1}. [{task.severity}] {task.title}</span>
                <p className="text-slate-600 mt-1">{task.description}</p>
              </li>
            ))}
          </ol>
        </section>
      )}

      {!report.locked && report.cursor_prompts.length > 0 && (
        <section className="mb-8">
          <h2 className="font-semibold text-lg mb-4">Cursor / AI coding prompts</h2>
          <div className="space-y-4">
            {report.cursor_prompts.map((cp) => (
              <CursorPromptBox key={cp.issue_id} prompt={cp.prompt} ruleId={cp.rule_id} />
            ))}
          </div>
        </section>
      )}

      {!report.locked && report.retest_checklist.length > 0 && (
        <section className="bg-white rounded-xl border p-6 mb-8">
          <h2 className="font-semibold text-lg mb-4">Retest checklist</h2>
          <ul className="space-y-2">
            {report.retest_checklist.map((item, i) => (
              <li key={i} className="flex items-start gap-2 text-sm text-slate-600">
                <input type="checkbox" className="mt-1" id={`check-${i}`} />
                <label htmlFor={`check-${i}`}>{item}</label>
              </li>
            ))}
          </ul>
        </section>
      )}

      <section className="text-xs text-slate-400 space-y-4 border-t pt-8">
        <div>
          <h3 className="font-medium text-slate-600 mb-1">Methodology</h3>
          <p>{report.methodology}</p>
        </div>
        <div>
          <h3 className="font-medium text-slate-600 mb-1">Disclaimer</h3>
          <p>{report.disclaimer}</p>
        </div>
      </section>
    </div>
  );
}
