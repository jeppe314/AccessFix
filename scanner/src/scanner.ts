import { chromium, type Page } from 'playwright';
import AxeBuilder from '@axe-core/playwright';
import path from 'path';
import type { ScanRequest, ScanResponse, AxeResult, CustomResult } from './types.js';

// Inline browser script as string to avoid tsx/esbuild injecting __name helpers
const CUSTOM_CHECKS_SCRIPT = `
(() => {
  const findings = [];

  const htmlLang = document.documentElement.getAttribute('lang');
  if (!htmlLang || htmlLang.trim() === '') {
    findings.push({
      rule_id: 'custom-html-lang',
      impact: 'serious',
      description: 'The html element must have a lang attribute',
      help: 'Page must have a lang attribute on the html element',
      tags: ['wcag2a', 'wcag311'],
      nodes: [{ target: ['html'], html: document.documentElement.outerHTML.slice(0, 200), failure_summary: 'html element is missing lang attribute' }],
    });
  }

  const headings = Array.from(document.querySelectorAll('h1, h2, h3, h4, h5, h6'));
  const h1s = headings.filter((h) => h.tagName === 'H1');
  if (h1s.length === 0) {
    findings.push({
      rule_id: 'custom-missing-h1', impact: 'moderate',
      description: 'Page should have exactly one h1 element',
      help: 'Add a single h1 element describing the main content',
      tags: ['wcag2a', 'wcag131'],
      nodes: [{ target: ['body'], html: '<body>', failure_summary: 'No h1 element found on page' }],
    });
  } else if (h1s.length > 1) {
    findings.push({
      rule_id: 'custom-multiple-h1', impact: 'moderate',
      description: 'Page has multiple h1 elements',
      help: 'Use only one h1 per page',
      tags: ['wcag2a', 'wcag131'],
      nodes: h1s.map((h) => ({ target: [h.id ? '#' + h.id : 'h1'], html: h.outerHTML.slice(0, 200), failure_summary: 'Multiple h1 elements found' })),
    });
  }

  const ids = new Map();
  document.querySelectorAll('[id]').forEach((el) => {
    if (!ids.has(el.id)) ids.set(el.id, []);
    ids.get(el.id).push(el);
  });
  ids.forEach((elements, id) => {
    if (elements.length > 1) {
      findings.push({
        rule_id: 'custom-duplicate-id', impact: 'critical',
        description: 'Duplicate id attribute values found',
        help: 'Each id must be unique on the page',
        tags: ['wcag2a', 'wcag411'],
        nodes: elements.map((el) => ({ target: ['#' + id], html: el.outerHTML.slice(0, 200), failure_summary: 'Duplicate id "' + id + '"' })),
      });
    }
  });

  document.querySelectorAll('input, textarea, select').forEach((input) => {
    const hasPlaceholder = input.placeholder && input.placeholder.trim() !== '';
    const hasLabel = input.labels && input.labels.length > 0;
    const hasAria = input.getAttribute('aria-label') || input.getAttribute('aria-labelledby');
    if (hasPlaceholder && !hasLabel && !hasAria) {
      const sel = input.id ? '#' + input.id : input.name ? input.tagName.toLowerCase() + '[name="' + input.name + '"]' : input.tagName.toLowerCase();
      findings.push({
        rule_id: 'custom-placeholder-only-label', impact: 'serious',
        description: 'Input uses placeholder as the only label',
        help: 'Add a visible label; placeholder text is not a reliable label',
        tags: ['wcag2aa', 'wcag332'],
        nodes: [{ target: [sel], html: input.outerHTML.slice(0, 200), failure_summary: 'Input has placeholder but no accessible label' }],
      });
    }
  });

  document.querySelectorAll('div[onclick], span[onclick], div[role="button"], span[role="button"]').forEach((el) => {
    const hasName = el.textContent?.trim() || el.getAttribute('aria-label') || el.getAttribute('aria-labelledby');
    if (!hasName) {
      findings.push({
        rule_id: 'custom-clickable-without-name', impact: 'serious',
        description: 'Clickable element has no accessible name',
        help: 'Add text content or aria-label to clickable elements',
        tags: ['wcag2a', 'wcag412'],
        nodes: [{ target: [el.id ? '#' + el.id : el.tagName.toLowerCase()], html: el.outerHTML.slice(0, 200), failure_summary: 'Clickable element lacks accessible name' }],
      });
    }
  });

  document.querySelectorAll('a, button').forEach((el) => {
    const text = el.textContent?.trim();
    const ariaLabel = el.getAttribute('aria-label');
    const ariaLabelledby = el.getAttribute('aria-labelledby');
    const hasImgAlt = el.querySelector('img[alt]');
    if (!text && !ariaLabel && !ariaLabelledby && !hasImgAlt) {
      findings.push({
        rule_id: 'custom-missing-accessible-name', impact: 'serious',
        description: 'Link or button has no accessible name',
        help: 'Add visible text or aria-label',
        tags: ['wcag2a', 'wcag412'],
        nodes: [{ target: [el.id ? '#' + el.id : el.tagName.toLowerCase()], html: el.outerHTML.slice(0, 200), failure_summary: 'Element has no accessible name' }],
      });
    }
  });

  return findings;
})()
`;

export async function scanPage(request: ScanRequest): Promise<ScanResponse> {
  const browser = await chromium.launch({ headless: true });
  const context = await browser.newContext({
    viewport: {
      width: request.viewport.width,
      height: request.viewport.height,
    },
    userAgent:
      'AccessFix Scanner/1.0 (Accessibility audit bot; +https://accessfix.dev)',
  });

  const page = await context.newPage();
  let statusCode: number | undefined;
  let title: string | undefined;
  let screenshotPath: string | undefined;
  let axeResults: AxeResult[] = [];
  let customResults: CustomResult[] = [];
  let links: string[] = [];

  try {
    const response = await page.goto(request.url, {
      waitUntil: 'networkidle',
      timeout: 30000,
    });

    statusCode = response?.status();
    title = await page.title();

    await page.waitForTimeout(1000);

    if (request.options.capture_screenshot) {
      const filename = sanitizeFilename(new URL(request.url).pathname || 'index') + '.png';
      const fullPath = path.join(request.storageDir, filename);
      await page.screenshot({ path: fullPath, fullPage: true });
      screenshotPath = fullPath;
    }

    if (request.options.run_axe) {
      const results = await new AxeBuilder({ page }).analyze();
      axeResults = results.violations.map((v) => ({
        rule_id: v.id,
        impact: v.impact || 'minor',
        description: v.description,
        help: v.help,
        tags: v.tags,
        nodes: v.nodes.map((n) => ({
          target: n.target.map(String),
          html: n.html,
          failure_summary: n.failureSummary,
        })),
      }));
    }

    if (request.options.run_custom_checks) {
      try {
        customResults = await runCustomChecks(page);
      } catch (err) {
        console.warn('Custom checks failed:', err);
      }
    }

    links = await extractLinks(page);
  } finally {
    await browser.close();
  }

  return {
    url: request.url,
    title,
    status_code: statusCode,
    screenshot_path: screenshotPath,
    axe_results: axeResults,
    custom_results: customResults,
    links,
  };
}

async function runCustomChecks(page: Page): Promise<CustomResult[]> {
  return page.evaluate(CUSTOM_CHECKS_SCRIPT);
}

async function extractLinks(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    return Array.from(document.querySelectorAll('a[href]'))
      .map((a) => (a as HTMLAnchorElement).href)
      .filter((href) => href.startsWith('http'));
  });
}

function sanitizeFilename(pathname: string): string {
  const name = pathname.replace(/\//g, '_').replace(/^_/, '') || 'index';
  return name.replace(/[^a-zA-Z0-9_-]/g, '_').slice(0, 100);
}
