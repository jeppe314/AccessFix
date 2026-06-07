# AccessFix

**WCAG reports your developers can actually fix.**

AccessFix scans public websites, widgets, forms, and app flows for accessibility issues and turns findings into prioritized, developer-ready fix tasks with screenshots, WCAG references, plain-language explanations, and AI coding prompts.

> Fast AI-assisted WCAG triage and remediation planning for web teams.

## Architecture

```
[React Frontend]  →  [Rust Axum API]  →  [PostgreSQL]
                              ↓              [Redis Queue]
                      [Scanner Worker]
                    (Playwright + axe-core)
                              ↓
                      [AI Report Worker]
```

## Quick start

### Prerequisites

- Rust 1.75+
- Node.js 20+
- Docker

### 1. Start infrastructure

```bash
docker compose up -d
cp .env.example .env
# Edit .env with your API keys (OpenAI, Stripe, Resend)
```

### 2. Run database migrations

```bash
cd backend && cargo run --bin migrate
```

### 3. Start services

```bash
# Terminal 1: Backend API
cd backend && cargo run

# Terminal 2: Scanner worker
cd scanner && npm install && npm run dev

# Terminal 3: Frontend
cd frontend && npm install && npm run dev
```

Open http://localhost:5173

## Project structure

```
├── backend/     Rust Axum API, jobs, AI, payments
├── scanner/     Node.js Playwright + axe-core worker
├── frontend/    React + Vite + Tailwind
└── docker-compose.yml
```

## API endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/scans` | Create scan |
| GET | `/api/scans/:id` | Scan status |
| GET | `/api/scans/:id/events` | Progress events |
| GET | `/api/scans/:id/report` | Full/preview report |
| POST | `/api/scans/:id/checkout` | Stripe checkout |
| GET | `/api/scans/:id/export/markdown` | Markdown export |
| GET | `/api/scans/:id/export/pdf` | PDF export |
| GET | `/api/scans/:id/export/cursor` | Cursor prompts |

## Disclaimer

AccessFix provides automated and AI-assisted accessibility analysis. It is not a full manual accessibility audit, legal compliance certification, or guarantee of WCAG conformance.

## License

Proprietary — All rights reserved.
