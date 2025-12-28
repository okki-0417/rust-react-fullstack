# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Full-stack application with a Rust backend API and React TypeScript frontend.

## Build and Run Commands

### Backend (api/)

```bash
cd api
cargo build          # Build
cargo run            # Run server (binds to http://127.0.0.1:8080)
cargo test           # Run tests
cargo clippy         # Lint
cargo fmt            # Format code
```

### Frontend (frontend/)

```bash
cd frontend
npm install          # Install dependencies
npm run dev          # Dev server with HMR
npm run build        # Build (tsc -b && vite build)
npm run lint         # ESLint
npm run preview      # Preview production build
```

## Architecture

```
rust-server/
├── api/                    # Rust backend (Axum)
│   └── src/
│       ├── main.rs         # Server entry, route configuration
│       ├── handlers/       # HTTP request handlers
│       └── models/         # Data structures (Serde serializable)
│
└── frontend/               # React TypeScript (Vite)
    └── src/
        ├── main.tsx        # React entry point
        ├── App.tsx         # Main component
        └── *.css           # Styles
```

## API Endpoints

- `GET /health` - Health check
- `GET /api/users` - List all users
- `GET /api/users/{id}` - Get user by ID

## Tech Stack

- **Backend**: Rust 2021, Axum 0.8, Tokio, Serde
- **Frontend**: React 19, TypeScript 5.9, Vite 7, ESLint
