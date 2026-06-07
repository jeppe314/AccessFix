export interface Viewport {
  width: number;
  height: number;
}

export interface ScanOptions {
  run_axe: boolean;
  capture_screenshot: boolean;
  run_custom_checks: boolean;
}

export interface ScanRequest {
  url: string;
  scanId: string;
  viewport: Viewport;
  options: ScanOptions;
  storageDir: string;
}

export interface AxeNode {
  target: string[];
  html?: string;
  failure_summary?: string;
}

export interface AxeResult {
  rule_id: string;
  impact: string;
  description: string;
  help: string;
  tags: string[];
  nodes: AxeNode[];
}

export interface CustomResult {
  rule_id: string;
  impact: string;
  description: string;
  help: string;
  tags: string[];
  nodes: AxeNode[];
}

export interface ScanResponse {
  url: string;
  title?: string;
  status_code?: number;
  screenshot_path?: string;
  axe_results: AxeResult[];
  custom_results: CustomResult[];
  links: string[];
}
