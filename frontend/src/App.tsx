import { BrowserRouter, Routes, Route } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { Layout } from './components/Layout';
import { HomePage } from './pages/HomePage';
import { ScanPage } from './pages/ScanPage';
import { PricingPage } from './pages/PricingPage';
import { SampleReportPage } from './pages/SampleReportPage';
import { DashboardPage } from './pages/DashboardPage';
import { ScanProgressPage } from './pages/ScanProgressPage';
import { ReportPage } from './pages/ReportPage';
import { MethodologyPage } from './pages/MethodologyPage';
import { LegalPage } from './pages/LegalPage';
import { AdminPage } from './pages/AdminPage';
import { BillingPage } from './pages/BillingPage';

const queryClient = new QueryClient({
  defaultOptions: { queries: { retry: 1, staleTime: 5000 } },
});

export default function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <Routes>
          <Route element={<Layout />}>
            <Route index element={<HomePage />} />
            <Route path="scan" element={<ScanPage />} />
            <Route path="pricing" element={<PricingPage />} />
            <Route path="sample-report" element={<SampleReportPage />} />
            <Route path="methodology" element={<MethodologyPage />} />
            <Route path="legal" element={<LegalPage />} />
            <Route path="dashboard" element={<DashboardPage />} />
            <Route path="billing" element={<BillingPage />} />
            <Route path="admin" element={<AdminPage />} />
            <Route path="scans/:id/progress" element={<ScanProgressPage />} />
            <Route path="scans/:id/report" element={<ReportPage />} />
          </Route>
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  );
}
