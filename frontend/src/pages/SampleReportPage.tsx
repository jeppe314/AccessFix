import { useQuery } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { api } from '../api/client';
import { IssueCard, ScoreCard, SeverityBadge } from '../components/IssueCard';

export function SampleReportPage() {
  const { data: report, isLoading } = useQuery({
    queryKey: ['sample-report'],
    queryFn: () => api.getSampleReport(),
  });

  if (isLoading || !report) {
    return <div className="max-w-4xl mx-auto px-4 py-12 text-center text-slate-500">Loading sample report...</div>;
  }

  return (
    <div className="max-w-4xl mx-auto px-4 py-12">
      <div className="mb-8">
        <span className="text-xs font-medium bg-brand-100 text-brand-700 px-2 py-1 rounded">Sample report</span>
        <h1 className="text-3xl font-bold mt-3">Example AccessFix Report</h1>
        <p className="text-slate-600 mt-2">{report.scan.url}</p>
      </div>

      <div className="grid sm:grid-cols-2 gap-6 mb-8">
        {report.scan.score != null && <ScoreCard score={report.scan.score} />}
        <div className="grid grid-cols-2 gap-3">
          {report.severity_counts.map((sc) => (
            <SeverityBadge key={sc.severity} severity={sc.severity} count={sc.count} />
          ))}
        </div>
      </div>

      {report.scan.executive_summary && (
        <section className="bg-white rounded-xl border p-6 mb-8">
          <h2 className="font-semibold text-lg mb-3">Executive summary</h2>
          <p className="text-slate-600 leading-relaxed">{report.scan.executive_summary}</p>
        </section>
      )}

      <section className="space-y-4 mb-8">
        <h2 className="font-semibold text-lg">Issues</h2>
        {report.issues.map((issue) => (
          <IssueCard key={issue.id} issue={issue} />
        ))}
      </section>

      {report.developer_tasks.length > 0 && (
        <section className="bg-white rounded-xl border p-6 mb-8">
          <h2 className="font-semibold text-lg mb-4">Developer tasks</h2>
          <ol className="space-y-3">
            {report.developer_tasks.map((task, i) => (
              <li key={task.id} className="text-sm">
                <span className="font-medium">{i + 1}. {task.title}</span>
                <span className="text-slate-600"> — {task.description}</span>
              </li>
            ))}
          </ol>
        </section>
      )}

      <div className="text-center mt-8">
        <Link to="/scan" className="bg-brand-600 text-white px-6 py-3 rounded-lg font-medium hover:bg-brand-700 transition">
          Scan your site
        </Link>
      </div>
    </div>
  );
}
