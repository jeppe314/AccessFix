export function LegalPage() {
  return (
    <div className="max-w-3xl mx-auto px-4 py-12">
      <h1 className="text-3xl font-bold mb-6">Legal & Disclaimer</h1>

      <div className="space-y-6 text-slate-600 leading-relaxed">
        <section>
          <h2 className="text-xl font-semibold text-slate-900 mb-3">Disclaimer</h2>
          <p>
            AccessFix provides automated and AI-assisted accessibility analysis. It is not a full
            manual accessibility audit, legal compliance certification, or guarantee of WCAG
            conformance. Automated tools can detect many technical issues, but some accessibility
            problems require manual testing with keyboard navigation, screen readers, and real user
            flows.
          </p>
        </section>

        <section>
          <h2 className="text-xl font-semibold text-slate-900 mb-3">Positioning</h2>
          <p>
            AccessFix offers fast AI-assisted WCAG triage and remediation planning for web teams.
            We help you find and fix technical accessibility issues — we do not certify legal
            compliance.
          </p>
        </section>

        <section>
          <h2 className="text-xl font-semibold text-slate-900 mb-3">Data handling</h2>
          <ul className="list-disc pl-5 space-y-2">
            <li>We scan only public URLs you submit</li>
            <li>Screenshots and scan results are stored to generate your report</li>
            <li>We do not scan localhost or private network addresses</li>
            <li>Contact us to request deletion of your scan data</li>
          </ul>
        </section>

        <section>
          <h2 className="text-xl font-semibold text-slate-900 mb-3">What automated tools can catch</h2>
          <p>
            Missing labels, color contrast issues, duplicate IDs, missing alt text, heading
            structure problems, and many ARIA violations. These are good starting points for
            remediation.
          </p>
        </section>

        <section>
          <h2 className="text-xl font-semibold text-slate-900 mb-3">What requires manual review</h2>
          <p>
            Keyboard navigation flows, screen reader announcements, focus management in modals,
            dynamic content updates, form validation UX, and overall user experience with
            assistive technology.
          </p>
        </section>
      </div>
    </div>
  );
}
