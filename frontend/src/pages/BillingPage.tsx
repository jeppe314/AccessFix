import { Link } from 'react-router-dom';

export function BillingPage() {
  return (
    <div className="max-w-2xl mx-auto px-4 py-12">
      <h1 className="text-3xl font-bold mb-2">Billing</h1>
      <p className="text-slate-600 mb-8">
        AccessFix uses one-time payments per report. No subscriptions.
      </p>
      <div className="bg-white rounded-xl border p-6 space-y-4">
        <p className="text-sm text-slate-600">
          To purchase a full report, run a free preview scan and click "Unlock full report" on
          the results page. Payment is processed securely via Stripe.
        </p>
        <Link to="/pricing" className="text-brand-600 hover:underline text-sm">
          View pricing →
        </Link>
      </div>
    </div>
  );
}
