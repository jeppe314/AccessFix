export function MethodologyPage() {
  return (
    <div className="max-w-3xl mx-auto px-4 py-12 prose prose-slate">
      <h1 className="text-3xl font-bold mb-6">Methodology</h1>

      <section className="space-y-4 text-slate-600 leading-relaxed">
        <h2 className="text-xl font-semibold text-slate-900">What we scan</h2>
        <ul className="list-disc pl-5 space-y-2">
          <li>Public web pages rendered in Chromium at 1440×900 desktop viewport</li>
          <li>Automated WCAG checks via axe-core</li>
          <li>Custom DOM checks (heading structure, lang attribute, duplicate IDs, placeholder-only inputs, focus visibility heuristics)</li>
          <li>Same-domain link discovery for multi-page scans (up to plan limit)</li>
        </ul>

        <h2 className="text-xl font-semibold text-slate-900 mt-8">What we don't scan</h2>
        <ul className="list-disc pl-5 space-y-2">
          <li>Login-protected or authenticated pages</li>
          <li>Localhost or internal network URLs</li>
          <li>Mobile/tablet viewports (coming soon)</li>
          <li>Complex user-recorded flows or modal interactions</li>
          <li>Screen reader or manual keyboard testing (available as manual add-on)</li>
        </ul>

        <h2 className="text-xl font-semibold text-slate-900 mt-8">Scoring</h2>
        <p>
          The accessibility score starts at 100 and subtracts points based on issue severity:
          critical (−12), serious (−6), moderate (−3), minor (−1). This is a heuristic to help
          prioritize fixes — not a legal compliance score.
        </p>

        <h2 className="text-xl font-semibold text-slate-900 mt-8">AI enrichment</h2>
        <p>
          AI generates plain-language explanations, developer tasks, and Cursor prompts based
          on automated findings. The scanner is the source of truth — AI explains and organizes,
          it does not invent issues.
        </p>
      </section>
    </div>
  );
}
