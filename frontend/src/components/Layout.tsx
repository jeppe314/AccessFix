import { Link, Outlet } from 'react-router-dom';
import { Shield } from 'lucide-react';

export function Layout() {
  return (
    <div className="min-h-screen flex flex-col">
      <header className="border-b border-slate-200 bg-white/80 backdrop-blur sticky top-0 z-50">
        <div className="max-w-6xl mx-auto px-4 h-16 flex items-center justify-between">
          <Link to="/" className="flex items-center gap-2 font-semibold text-brand-700">
            <Shield className="w-6 h-6" />
            AccessFix
          </Link>
          <nav className="flex items-center gap-6 text-sm">
            <Link to="/scan" className="text-slate-600 hover:text-brand-600">Scan</Link>
            <Link to="/pricing" className="text-slate-600 hover:text-brand-600">Pricing</Link>
            <Link to="/sample-report" className="text-slate-600 hover:text-brand-600">Sample</Link>
            <Link to="/methodology" className="text-slate-600 hover:text-brand-600">Methodology</Link>
            <Link to="/dashboard" className="text-slate-600 hover:text-brand-600">Dashboard</Link>
            <Link
              to="/scan"
              className="bg-brand-600 text-white px-4 py-2 rounded-lg hover:bg-brand-700 transition"
            >
              Start scan
            </Link>
          </nav>
        </div>
      </header>
      <main className="flex-1">
        <Outlet />
      </main>
      <footer className="border-t border-slate-200 bg-white py-8 mt-auto">
        <div className="max-w-6xl mx-auto px-4 flex flex-col md:flex-row justify-between gap-4 text-sm text-slate-500">
          <p>© {new Date().getFullYear()} AccessFix — WCAG reports your developers can actually fix.</p>
          <div className="flex gap-4">
            <Link to="/legal" className="hover:text-brand-600">Legal & Disclaimer</Link>
            <Link to="/methodology" className="hover:text-brand-600">Methodology</Link>
          </div>
        </div>
      </footer>
    </div>
  );
}
