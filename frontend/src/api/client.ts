import type { CheckoutResponse, PricingTier, Report, Scan, ScanEvent, ScanType } from '../types';

const API_BASE = '/api';

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    headers: { 'Content-Type': 'application/json', ...options?.headers },
    ...options,
  });

  if (!res.ok) {
    const body = await res.json().catch(() => ({ error: res.statusText }));
    throw new Error(body.error || `Request failed: ${res.status}`);
  }

  return res.json();
}

export const api = {
  createScan: (url: string, email: string, scan_type: ScanType = 'preview') =>
    request<{ scan: Scan }>('/scans', {
      method: 'POST',
      body: JSON.stringify({ url, email, scan_type }),
    }),

  getScan: (id: string) => request<Scan>(`/scans/${id}`),

  getScanEvents: (id: string) => request<ScanEvent[]>(`/scans/${id}/events`),

  getReport: (id: string) => request<Report>(`/scans/${id}/report`),

  getSampleReport: () => request<Report>('/sample-report'),

  getPricing: () => request<{ tiers: PricingTier[]; currency: string }>('/pricing'),

  createCheckout: (id: string, scan_type: ScanType) =>
    request<CheckoutResponse>(`/scans/${id}/checkout`, {
      method: 'POST',
      body: JSON.stringify({ scan_type }),
    }),

  listScans: (email: string) => request<Scan[]>(`/dashboard/${encodeURIComponent(email)}`),

  listAdminScans: (email: string) =>
    request<Scan[]>(`/admin/scans?email=${encodeURIComponent(email)}`),

  listAdminUsers: (email: string) =>
    request<Array<{ id: string; email: string; is_admin: boolean; created_at: string }>>(
      `/admin/users?email=${encodeURIComponent(email)}`
    ),

  listAdminErrors: (email: string) =>
    request<Scan[]>(`/admin/errors?email=${encodeURIComponent(email)}`),

  exportUrl: (id: string, format: 'markdown' | 'pdf' | 'cursor') =>
    `${API_BASE}/scans/${id}/export/${format}`,
};
