# Rehab

[![CI](https://github.com/Pegasos2005/TFG-App/actions/workflows/ci.yml/badge.svg)](https://github.com/Pegasos2005/TFG-App/actions/workflows/ci.yml)

Aplicación web (PWA) para la gestión de pacientes de un centro de rehabilitación que recibe clientes de Suecia. Sustituye las hojas de cálculo, una antigua app de planes de ejercicios y los correos que hoy se envían a los pacientes.

Trabajo de Fin de Grado (Grado en Ingeniería Informática).

## Stack

- **Backend:** Rust, Axum, SQLx y PostgreSQL, con arquitectura hexagonal.
- **Frontend:** Angular como PWA.
- **Despliegue:** Docker Compose.

## Estructura

```
backend/    API en Rust (workspace de Cargo)
frontend/   PWA en Angular
docs/       Requisitos, modelo de datos y dudas abiertas
docker-compose.yml
```

## Arrancar en local

Requisitos: Docker, [rustup](https://rustup.rs) y Node 24 (`frontend/.nvmrc`).

```bash
# 1. Base de datos
cp .env.example .env          # y cambia los valores
docker compose up -d

# 2. Backend
cd backend
cargo run

# 3. Frontend (en otra terminal)
cd frontend
npm install
npm start                     # http://localhost:4200
```

## Comprobaciones

Las mismas que ejecuta la integración continua en cada *push*:

```bash
# Backend (con la base de datos arrancada)
cd backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Frontend
cd frontend
npm run lint
npm run format:check
npm test
npm run build
```

Herramienta de migraciones, con la misma versión que SQLx:

```bash
cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features rustls,postgres
```

## Documentación

Los requisitos y las decisiones de diseño están en [`docs/`](docs/). La arquitectura se explica en [`docs/arquitectura.md`](docs/arquitectura.md).
