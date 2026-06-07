import { Link } from 'react-router-dom';
import { ArrowRight, CheckCircle, Code, FileText, Scan } from 'lucide-react';
import { UrlScanForm } from '../components/UrlScanForm';

export function HomePage() {
  return (
    <div>
      <section className="bg-gradient-to-b from-brand-50 to-slate-50 py-20 px-4">
        <div className="max-w-4xl mx-auto text-center">
          <h1 className="text-4xl md:text-5xl font-bold text-slate-900 leading-tight">
            WCAG reports your developers can actually fix
          </h1>
          <p className="mt-6 text-lg text-slate-600 max-w-2xl mx-auto leading-relaxed">
            Scan your website, widget, form, or app flow and get prioritized accessibility issues,
            screenshots, WCAG references, and Cursor-ready fix tasks.
          </p>
          <div className="mt-10 max-w-md mx-auto">
            <UrlScanForm compact />
          </div>
          <p className="mt-4 text-sm text-slate-500">
            Free preview · No credit card required
          </p>
        </div>
      </section>

      <section className="py-16 px-4 max-w-5xl mx-auto">
        <h2 className="text-2xl font-bold text-center mb-10">How AccessFix is different</h2>
        <div className="grid md:grid-cols-3 gap-8">
          {[
            {
              icon: Scan,
              title: 'Automated scanning',
              desc: 'Playwright + axe-core finds real WCAG violations with screenshots and DOM evidence.',
            },
            {
              icon: FileText,
              title: 'Developer-ready tasks',
              desc: 'Plain-language explanations, fix suggestions, and acceptance criteria — not raw tool output.',
            },
            {
              icon: Code,
              title: 'Cursor-ready prompts',
              desc: 'Copy-paste AI coding prompts to fix each issue in your codebase.',
            },
          ].map(({ icon: Icon, title, desc }) => (
            <div key={title} className="bg-white rounded-xl border p-6">
              <Icon className="w-8 h-8 text-brand-600 mb-4" />
              <h3 className="font-semibold text-lg">{title}</h3>
              <p className="text-slate-600 mt-2 text-sm leading-relaxed">{desc}</p>
            </div>
          ))}
        </div>
      </section>

      <section className="py-16 px-4 bg-white border-y">
        <div className="max-w-3xl mx-auto">
          <h2 className="text-2xl font-bold text-center mb-8">Before vs After</h2>
          <div className="grid md:grid-cols-2 gap-6">
            <div className="bg-red-50 border border-red-200 rounded-xl p-6">
              <p className="text-xs font-medium text-red-600 uppercase mb-2">Typical scanner</p>
              <p className="font-mono text-sm text-red-900">Form element must have labels</p>
            </div>
            <div className="bg-emerald-50 border border-emerald-200 rounded-xl p-6">
              <p className="text-xs font-medium text-emerald-600 uppercase mb-2">AccessFix</p>
              <p className="text-sm text-emerald-900 leading-relaxed">
                The email input in your contact form has no accessible label. Screen reader users
                may not know what the field is for. Add a visible label using <code className="bg-emerald-100 px-1 rounded">for</code> and <code className="bg-emerald-100 px-1 rounded">id</code>.
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="py-16 px-4 max-w-5xl mx-auto">
        <h2 className="text-2xl font-bold text-center mb-10">Who it's for</h2>
        <div className="grid sm:grid-cols-2 md:grid-cols-3 gap-4">
          {['SaaS companies', 'Web agencies', 'Ecommerce stores', 'Edtech companies', 'Startups selling to EU/public sector', 'Teams with forms & widgets'].map((item) => (
            <div key={item} className="flex items-center gap-2 text-slate-700">
              <CheckCircle className="w-5 h-5 text-brand-600 shrink-0" />
              {item}
            </div>
          ))}
        </div>
        <div className="text-center mt-10">
          <Link
            to="/sample-report"
            className="inline-flex items-center gap-2 text-brand-600 font-medium hover:text-brand-700"
          >
            View sample report <ArrowRight className="w-4 h-4" />
          </Link>
        </div>
      </section>
    </div>
  );
}
