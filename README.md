# Privacy-Preserving Mobile Screenshot RAG

An offline-first, privacy-preserving Retrieval-Augmented Generation (RAG) system for mobile screenshots. Built with a Rust (`actix-web`) backend, a SvelteKit + TypeScript + Capacitor Android frontend, and an embedded Qdrant vector store, this app lets users search, organize, and verify information from their screenshots without sending private data to external cloud servers.

## Overview & Motivation

Mobile users often take screenshots of boarding passes, hotel bookings, receipts, event flyers, and reference codes. Standard cloud AI assistants require uploading raw images to third-party servers—creating privacy risks when screenshots contain bank cards, passwords, IBANs, or two-factor authentication (2FA) codes—and often invent answers without showing visual proof.

This project solves both problems through four core principles:

- Strict Scoped Ingestion: Monitors only the Android `Screenshots` folder, ignoring personal camera roll photos.
- On-Device Privacy Scrubbing: Masks sensitive Personally Identifiable Information (PII) locally using Regex and lightweight Named Entity Recognition (NER) before indexing or optional cloud fallback.
- Spatially Grounded Verification (CRAG): Links every answer to normalized OCR bounding-box coordinates to highlight exact source words on the original screenshot and reject unsupported guesses.
- Lightweight Offline Execution: Runs within a 100–300 MB RAM budget on mobile devices using local ONNX embeddings and embedded Qdrant storage.

## How the System Works

1. Android Client (Capacitor): Watches the device `Screenshots` directory and sends new image paths to the local backend over loopback HTTP.
2. Deduplication: Computes a `SHA-256` hash for each image and skips exact duplicates immediately.
3. Local OCR: Extracts text along with normalized word coordinates.
4. PII Redaction: Masks payment card numbers, IBANs, passwords, and 2FA codes using compiled Rust Regex rules and lightweight NER.
5. Vector Indexing: Generates 768-dimensional embeddings locally via ONNX Runtime Mobile (within 100–300 MB RAM) and saves redacted chunks and coordinates in embedded Qdrant.
6. Graph Entity Extraction: Extracts dates, locations, and prices to group related screenshots (such as flights and hotels) under a shared `event_cluster_id`.
7. Spatial Answer Checker: Verifies retrieved claims against source OCR coordinates and renders highlight boxes plus a `Checked` badge on the SvelteKit canvas.
8. Adaptive Inference Router: Routes queries to an on-device Small Language Model on high-RAM phones, or falls back to an encrypted TLS 1.3 cloud API using only PII-scrubbed text on low-RAM phones.

## Core Functional Requirements

- 01: Scoped Gallery Ingestion (Must Have) uses Capacitor Android MediaStore permissions to watch only the `Screenshots` folder, completely ignoring general camera photographs.
- 02: Rust API & SHA-256 Deduplication (Must Have) asynchronous `actix-web` and `tokio` endpoints (`/api/ingest`, `/api/query`, `/api/verify`) compute SHA-256 fingerprints to skip duplicate images before OCR or embedding runs.
- 03: On-Device PII Redaction Engine (Must Have) applies compiled Rust Regex rules and lightweight NER immediately after OCR to mask bank cards, IBANs, passwords, and 2FA codes before storage or cloud fallback.
- 04: ONNX Embeddings & Embedded Qdrant (Must Have) generates 768-dimensional dense vectors locally within a 100–300 MB RAM limit and stores sanitized text chunks alongside bounding-box coordinates offline.
- 05: Spatial Verification & Canvas Overlay (Must Have) runs a Corrective RAG (CRAG) verification loop that cross-checks dates, prices, and codes against OCR coordinates, displaying a `Checked` badge and highlight boxes on the screenshot canvas.
- 06: GraphRAG Event Clustering (Should Have) extracts dates, locations, and prices to link related captures (such as flight tickets, hotel bookings, and map pins) into unified chronological timelines.
- 07: Adaptive Inference Router (Should Have) detects available device RAM to route queries either to an on-device Small Language Model (high-RAM devices) or an encrypted TLS 1.3 cloud API fallback using only sanitized text (low-RAM devices).

## Persistent Data Schema

All persistent data stays inside Android's private application sandbox across three linked structures:

- `SCREENSHOTS`: Stores `screenshot_id` (UUID), `file_path`, `sha256_hash` (unique), `captured_at` (timestamp), and `processing_status`.
- `OCR_CHUNKS`: Stores `chunk_id` (UUID), `screenshot_id`, `masked_text` (PII-scrubbed), `bbox_json` (normalized `{x, y, w, h}` coordinates), and `vector_embedding` (768-dimensional float vector in embedded Qdrant).
- `GRAPH_ENTITIES`: Stores `entity_id` (UUID), `screenshot_id`, `entity_type` (Date, Location, Price, Reference), `entity_value`, and `event_cluster_id` (UUID) for timeline grouping.

## Repository Structure

```text
privacy-screenshot-rag/
  client/          SvelteKit, TypeScript, and Capacitor Android app
  server/          Rust (actix-web) local backend engine
  benchmarks/      150 synthetic Figma screenshots and 50 test questions
  .env.example     Safe environment variable template
  .gitignore       Excludes .env, /target, /node_modules, and /build
```

### Key Subfolders

- `client/src/lib/components/` – UI components including `BoundingBoxCanvas.svelte` and `TimelineView.svelte`.
- `client/src/lib/services/` – Local backend API client and Android MediaStore folder listener.
- `server/src/api/` – REST route handlers (`/api/ingest`, `/api/query`, `/api/verify`).
- `server/src/privacy/` – Regex/NER PII redaction and SHA-256 deduplication logic.
- `server/src/vector/` – Local ONNX embedding runner and embedded Qdrant client.
- `server/src/graph/` – Entity extractor and `event_cluster_id` timeline builder.

## Technology Stack

- Backend: Rust, `actix-web`, `tokio`, `serde`, `regex`, ONNX Runtime Mobile, Embedded Qdrant (`qdrant-client`)
- Frontend & Mobile: SvelteKit, TypeScript, HTML5 Canvas, Capacitor (`@capacitor/core`, `@capacitor/android`)
- Cloud Fallback (Low-RAM Profile Only): Encrypted TLS 1.3 API inference strictly limited to PII-sanitized text chunks
- Testing & Design: Figma (150 synthetic test screenshots), `cargo test`, Vitest

## Setup & Installation

### 1. First Steps

- Rust Toolchain: `rustup` with stable `rustc` and `cargo`
- Node.js: v20 LTS or newer (`npm`)
- Mobile Tools: Android Studio and Android SDK (for emulator or device testing)

### 2. Clone anda Configure Environment

```bash
git clone [https://github.com/](https://github.com/)<your-username>/privacy-screenshot-rag.git
cd privacy-screenshot-rag
git checkout dev

# Create your local environment file from the template
cp .env.example .env
```

Update `.env` with your local paths (do not commit `.env` to Git):

```env
GEMINI_API_KEY=your_api_key_here
QDRANT_STORAGE_PATH=./data/qdrant
ONNX_MODEL_PATH=./models/embedding.onnx
```

### 3. Run and Test the Rust Backend (`/server`)

```bash
cd server
cargo test          # Runs unit tests for PII redaction, hashing, and verification
cargo run           # Starts the local actix-web server on 127.0.0.1:8080
```

### 4. Build the SvelteKit and Capacitor Client (`/client`)

```bash
cd client
npm install         # Installs locked frontend and Capacitor dependencies
npm run build       # Compiles SvelteKit into static web files

# Optional: Generate and sync the Android project
npx cap add android
npx cap sync android
```

## Verification & Benchmarking Targets

No real personal screenshots or human subjects are used during evaluation. All testing uses 150 synthetic screenshots designed in Figma and 50 golden test questions across three target profiles (High-RAM smartphone, Low-RAM smartphone, and Raspberry Pi edge server):

- 01 (SHA-256 Duplicate Prevention): 100% of exact duplicate screenshots skipped; 0 duplicate vectors written to Qdrant.
- 02 (On-Device PII Redaction): At least 95% precision and recall across bank cards, IBANs, passwords, and 2FA codes; 0 raw secrets leaked.
- 03 (Spatial Bounding-Box Overlay): Highlight boxes align accurately over supporting source words on the screenshot canvas.
- 04 (Hallucination Checker / CRAG): Rejects unsupported claims on unanswerable queries instead of inventing facts.
- 05 (Three-Way Hardware Benchmark): Local ONNX memory stays within 100–300 MB RAM; vector search completes in under 500 ms.

## Project Scope Boundaries

- No Continuous Screen Recording: Only static images saved to the Android `Screenshots` folder are processed.
- Android-First Packaging: Native mobile packaging targets Android via Capacitor, while SvelteKit compiles to standard cross-platform web bundles.
- Synthetic Evaluation Only: All test data is synthetically created in Figma to comply with GDPR data-minimization and privacy-by-design principles.

## Development Workflow

This repository uses a protected Git workflow and a Scrumban board (`Backlog` -> `Ready` -> `In Progress` -> `In Review` -> `Done`):

- `main`: Protected branch containing verified milestones (requires Pull Request review).
- `dev`: Primary integration branch for completed Semester 2 features.
