import { UrlScanForm } from '../components/UrlScanForm';

export function ScanPage() {
  return (
    <div className="max-w-2xl mx-auto px-4 py-12">
      <h1 className="text-3xl font-bold mb-2">Scan a website</h1>
      <p className="text-slate-600 mb-8">
        Enter a public URL to run an accessibility scan. We'll check for WCAG issues and generate
        developer-ready fix tasks.
      </p>
      <div className="bg-white rounded-2xl border border-slate-200 p-8">
        <UrlScanForm />
      </div>
      <p className="text-xs text-slate-400 mt-4">
        Only public URLs are supported. Localhost and internal networks are blocked for security.
      </p>
    </div>
  );
}
