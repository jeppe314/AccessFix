export type ScanStatus =
  | 'pending'
  | 'queued'
  | 'crawling'
  | 'scanning'
  | 'enriching'
  | 'completed'
  | 'failed';

export type ScanType = 'preview' | 'single_page' | 'small_site' | 'pro';

export type IssueSeverity = 'critical' | 'serious' | 'moderate' | 'minor';

export interface Scan {
  id: string;
  email: string;
  url: string;
  status: ScanStatus;
  scan_type: ScanType;
  max_pages: number;
  score: number | null;
  paid: boolean;
  executive_summary: string | null;
  error_message: string | null;
  started_at: string | null;
  completed_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface ScanEvent {
  id: string;
  scan_id: string;
  event_type: string;
  message: string;
  created_at: string;
}

export interface Issue {
  id: string;
  page_url: string | null;
  rule_id: string;
  wcag_refs: string[];
  severity: IssueSeverity;
  selector: string | null;
  html_snippet: string | null;
  screenshot_url: string | null;
  raw_message: string;
  ai_summary: string | null;
  ai_impact: string | null;
  ai_fix: string | null;
  ai_task: string | null;
  ai_cursor_prompt: string | null;
  ai_acceptance_criteria: string | null;
  component_type: string | null;
}

export interface Report {
  scan: {
    id: string;
    url: string;
    status: ScanStatus;
    scan_type: ScanType;
    score: number | null;
    paid: boolean;
    executive_summary: string | null;
    issue_count: number;
    pages_scanned: number;
    created_at: string;
    completed_at: string | null;
  };
  pages: Array<{
    id: string;
    url: string;
    title: string | null;
    status_code: number | null;
    screenshot_url: string | null;
    issue_count: number;
  }>;
  severity_counts: Array<{ severity: IssueSeverity; count: number }>;
  issues: Issue[];
  top_priority: Issue[];
  developer_tasks: Array<{
    id: string;
    title: string;
    description: string;
    severity: IssueSeverity;
    page_url: string | null;
  }>;
  cursor_prompts: Array<{ issue_id: string; rule_id: string; prompt: string }>;
  retest_checklist: string[];
  methodology: string;
  disclaimer: string;
  locked: boolean;
  preview_limit: number | null;
}

export interface PricingTier {
  id: string;
  name: string;
  price_sek: number;
  max_pages: number;
  features: string[];
}

export interface CheckoutResponse {
  checkout_url: string | null;
  session_id: string | null;
  demo_mode: boolean;
  message: string | null;
}
