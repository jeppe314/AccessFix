.PHONY: dev infra migrate backend scanner frontend build test

infra:
	docker compose up -d

migrate:
	cd backend && cargo run --bin migrate

backend:
	cd backend && cargo run

scanner:
	cd scanner && npm run dev

frontend:
	cd frontend && npm run dev

build:
	cd backend && cargo build --release
	cd frontend && npm run build
	cd scanner && npm run build

test-e2e:
	cd backend && cargo test
	cd frontend && npm run build
