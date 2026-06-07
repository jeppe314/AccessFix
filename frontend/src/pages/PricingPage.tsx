import { useQuery } from '@tanstack/react-query';
import { Check } from 'lucide-react';
import { Link } from 'react-router-dom';
import { api } from '../api/client';
import { formatPrice } from '../lib/utils';

export function PricingPage() {
  const { data } = useQuery({
    queryKey: ['pricing'],
    queryFn: () => api.getPricing(),
  });

  const tiers = data?.tiers || [];

  return (
    <div className="max-w-5xl mx-auto px-4 py-12">
      <div className="text-center mb-12">
        <h1 className="text-3xl font-bold">Pricing</h1>
        <p className="text-slate-600 mt-2">One-time reports. No subscription required.</p>
      </div>
      <div className="grid md:grid-cols-2 lg:grid-cols-4 gap-6">
        {tiers.map((tier, i) => (
          <div
            key={tier.id}
            className={`bg-white rounded-2xl border p-6 flex flex-col ${
              i === 2 ? 'border-brand-500 ring-2 ring-brand-500/20' : 'border-slate-200'
            }`}
          >
            {i === 2 && (
              <span className="text-xs font-medium text-brand-600 bg-brand-50 px-2 py-1 rounded self-start mb-3">
                Most popular
              </span>
            )}
            <h2 className="text-lg font-semibold">{tier.name}</h2>
            <div className="text-3xl font-bold mt-2">{formatPrice(tier.price_sek)}</div>
            <p className="text-sm text-slate-500 mt-1">Up to {tier.max_pages} page{tier.max_pages > 1 ? 's' : ''}</p>
            <ul className="mt-6 space-y-2 flex-1">
              {tier.features.map((f) => (
                <li key={f} className="flex items-start gap-2 text-sm text-slate-600">
                  <Check className="w-4 h-4 text-brand-600 shrink-0 mt-0.5" />
                  {f}
                </li>
              ))}
            </ul>
            <Link
              to="/scan"
              className={`mt-6 block text-center py-2 rounded-lg font-medium transition ${
                i === 2
                  ? 'bg-brand-600 text-white hover:bg-brand-700'
                  : 'border border-slate-300 hover:bg-slate-50'
              }`}
            >
              Get started
            </Link>
          </div>
        ))}
      </div>
      <div className="mt-12 bg-slate-100 rounded-2xl p-8 text-center">
        <h3 className="font-semibold text-lg">Manual review add-on</h3>
        <p className="text-slate-600 mt-2 text-sm max-w-xl mx-auto">
          Human keyboard review + screen reader spot check + expert prioritization. From 7,500 SEK.
          Contact us after your automated report.
        </p>
      </div>
    </div>
  );
}
