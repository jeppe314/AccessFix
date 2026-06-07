import express from 'express';
import path from 'path';
import fs from 'fs/promises';
import { scanPage } from './scanner.js';

const app = express();
app.use(express.json({ limit: '1mb' }));

const PORT = process.env.PORT || 3001;

app.get('/health', (_req, res) => {
  res.json({ status: 'ok' });
});

app.post('/scan', async (req, res) => {
  try {
    const { scan_id, url, viewport, options, storage_dir } = req.body;

    if (!url || !scan_id) {
      res.status(400).json({ error: 'scan_id and url are required' });
      return;
    }

    const dir = storage_dir || path.join(process.cwd(), 'storage', 'scans', scan_id);
    await fs.mkdir(dir, { recursive: true });

    const result = await scanPage({
      url,
      scanId: scan_id,
      viewport: viewport || { width: 1440, height: 900 },
      options: options || { run_axe: true, capture_screenshot: true, run_custom_checks: true },
      storageDir: dir,
    });

    res.json(result);
  } catch (err) {
    console.error('Scan error:', err);
    res.status(500).json({ error: String(err) });
  }
});

app.listen(PORT, () => {
  console.log(`AccessFix scanner listening on port ${PORT}`);
});
