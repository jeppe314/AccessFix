import { cn, severityColor } from '../lib/utils';
import type { Issue, IssueSeverity } from '../types';

interface Props {
  issue: Issue;
  locked?: boolean;
}

export function IssueCard({ issue, locked = false }: Props) {
  return (
    <article className={cn('bg-white rounded-xl border border-slate-200 p-6 space-y-4', locked && 'relative overflow-hidden')}>
      {locked && (
        <div className="absolute inset-0 bg-white/60 backdrop-blur-sm z-10 flex items-center justify-center">
          <span className="text-sm font-medium text-slate-500">Unlock full report to view</span>
        </div>
      )}
      <div className="flex items-start justify-between gap-4">
        <div>
          <span className={cn('inline-block px-2 py-0.5 rounded text-xs font-medium border capitalize', severityColor(issue.severity))}>
            {issue.severity}
          </span>
          <h3 className="text-lg font-semibold mt-2">{issue.rule_id}</h3>
        </div>
      </div>

      {issue.page_url && (
        <p className="text-sm text-slate-500">
          <span className="font-medium">Page:</span> {issue.page_url}
        </p>
      )}

      {issue.wcag_refs.length > 0 && (
        <p className="text-sm">
          <span className="font-medium text-slate-700">WCAG:</span>{' '}
          <span className="text-brand-700">{issue.wcag_refs.join(' / ')}</span>
        </p>
      )}

      {issue.selector && (
        <p className="text-sm font-mono bg-slate-50 px-3 py-2 rounded border text-slate-700 break-all">
          {issue.selector}
        </p>
      )}

      {issue.ai_summary && (
        <section>
          <h4 className="text-sm font-semibold text-slate-800 mb-1">Problem</h4>
          <p className="text-slate-600 text-sm leading-relaxed">{issue.ai_summary}</p>
        </section>
      )}

      {issue.ai_impact && (
        <section>
          <h4 className="text-sm font-semibold text-slate-800 mb-1">Why it matters</h4>
          <p className="text-slate-600 text-sm leading-relaxed">{issue.ai_impact}</p>
        </section>
      )}

      {issue.ai_fix && (
        <section>
          <h4 className="text-sm font-semibold text-slate-800 mb-1">Suggested fix</h4>
          <p className="text-slate-600 text-sm leading-relaxed whitespace-pre-wrap">{issue.ai_fix}</p>
        </section>
      )}

      {issue.html_snippet && (
        <pre className="text-xs bg-slate-900 text-slate-100 p-3 rounded-lg overflow-x-auto">
          {issue.html_snippet}
        </pre>
      )}

      {issue.ai_acceptance_criteria && (
        <section>
          <h4 className="text-sm font-semibold text-slate-800 mb-1">Acceptance criteria</h4>
          <p className="text-slate-600 text-sm whitespace-pre-wrap">{issue.ai_acceptance_criteria}</p>
        </section>
      )}
    </article>
  );
}

export function SeverityBadge({ severity, count }: { severity: IssueSeverity; count: number }) {
  return (
    <div className={cn('px-4 py-3 rounded-lg border text-center', severityColor(severity))}>
      <div className="text-2xl font-bold">{count}</div>
      <div className="text-xs capitalize mt-1">{severity}</div>
    </div>
  );
}

export function ScoreCard({ score }: { score: number }) {
  const color = score >= 80 ? 'text-emerald-600' : score >= 60 ? 'text-yellow-600' : score >= 40 ? 'text-orange-600' : 'text-red-600';
  return (
    <div className="bg-white rounded-xl border border-slate-200 p-6 text-center">
      <div className={cn('text-5xl font-bold', color)}>{score}</div>
      <div className="text-slate-500 text-sm mt-1">/ 100 heuristic score</div>
      <p className="text-xs text-slate-400 mt-3">Not a legal compliance certification</p>
    </div>
  );
}
