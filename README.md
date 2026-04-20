# Rust Bible WebAPI

A small, production-shaped REST API that serves Bible translations, books, chapters, verses and full-text search, written in async Rust and backed by PostgreSQL.

The project is deliberately scoped so the interesting parts are architectural rather than feature sprawl: a clean crate-per-layer workspace, trait-driven dependency inversion, and a thin HTTP layer over a well-indexed Postgres schema (including a `tsvector` full-text search column).

## What it does

It exposes a single versionless HTTP API for querying scripture across multiple translations and languages:

| Method | Route | Purpose |
| --- | --- | --- |
| `GET` | `/translations` | List translations. Optional `?lang=<code>` filter. |
| `GET` | `/translations/{t_id}/books` | List the books for a translation, with translation-specific names and abbreviations. |
| `GET` | `/translations/{t_id}/books/{b_id}/chapters` | Chapter count for a book. |
| `GET` | `/translations/{t_id}/books/{b_id}/chapters/{chapter}/verses` | Verse count for a chapter. |
| `GET` | `/translations/{t_id}/books/{b_id}/chapters/{chapter}/verses/{verse}` | Fetch a single verse (`5`) or a range (`5-8`). |
| `GET` | `/translations/{t_id}/search?search_text=...` | Full-text search over all verses in a translation. |

Two small conveniences:

- `t_id` accepts either a numeric id or a translation code (e.g. `KJV`). `b_id` likewise accepts a numeric id or a book abbreviation. The API resolves both transparently.
- The verse endpoint parses `5-8` style ranges via regex and routes to a range query; a single integer falls through to a single-verse query.

## Architecture

The workspace is split into four crates, each with a single responsibility. Dependencies only flow inward, toward `domain`:

```
app  ──▶  api  ──▶  domain  ◀──  data
 │                     ▲
 └─────── composes ────┘
```

- **`domain/`** — pure business layer. Defines the core models (`Translation`, `Book`, `BookWithName`, `Verse`, `SearchedVerse`) and the repository **traits** (`TranslationRepository`, `BookRepository`, `VerseRepository`) using `async_trait`. It also exposes the `AppState` struct, which holds `Arc<dyn Repository>` trait objects — no crate outside `data` ever knows a concrete implementation exists.
- **`data/`** — PostgreSQL adapter. Implements each domain trait as `PgTranslationRepository`, `PgBookRepository`, `PgVerseRepository` over an `sqlx::PgPool`. Also owns the SQL migrations.
- **`api/`** — HTTP layer built on Axum. Just route wiring, path/query extraction, input validation, and mapping domain results into response DTOs. Handlers receive `State<AppState>` and never touch SQL.
- **`app/`** — the binary. Loads `.env`, creates the Postgres pool, wires the concrete repositories into `AppState`, and hands control to `api::start`.

This is the standard hexagonal / ports-and-adapters layout: the domain defines the abstractions, the data layer depends on the domain (not the other way round), and swapping Postgres for, say, an in-memory repo for tests is a matter of substituting the `Arc<dyn …>` at composition time in `main.rs`.

## Tech stack

- **Rust** (workspace, `resolver = "3"`)
- **[Axum](https://github.com/tokio-rs/axum) 0.8** for routing, extractors and JSON responses
- **[Tokio](https://tokio.rs) 1.48** as the async runtime
- **[SQLx](https://github.com/launchbadge/sqlx) 0.8** with raw, compile-time-checked SQL against PostgreSQL 17 (no ORM)
- **Serde** for JSON serialization
- **`async-trait`** for async trait definitions
- **`dotenvy`** for environment loading
- **`regex`** for the verse-range parser

## Database design

The schema is small but deliberate:

- `translations` — one row per Bible version (KJV, NIV, …), with `code` and `lang`.
- `books` — translation-agnostic canonical book list with a `seq` and a testament tag (`ot` / `nt` / `ap`).
- `book_names` — translation-specific names and abbreviations, joined `(translation_id, book_id)`.
- `verses` — `(translation_id, book_id, chapter, verse) → text`, plus a generated `tsv TSVECTOR` column for full-text search.

Indexing is tuned for the actual query patterns:

- `(translation_id, book_id, chapter)` — drives chapter/verse count and range reads.
- `(book_id, chapter, verse)` — cross-translation lookups (same verse in different versions).
- A `GIN` index on the generated `tsv` column — powers the search endpoint using Postgres' native FTS, ranked with the `<=>` distance operator and capped at 50 results.

All search logic lives in the database. The Rust side just ships a query string and receives ranked rows.

## Running it

Prerequisites: Rust toolchain, Docker (or a local PostgreSQL 17), and `sqlx-cli` for migrations.

```bash
# 1. Configure the environment
cat > .env <<'EOF'
DB_USER=bybel
DB_PASSWORD=bybel
DB_NAME=bybel
DATABASE_URL=postgres://bybel:bybel@127.0.0.1:8001/bybel
EOF

# 2. External Docker network and volume referenced by docker-compose.yml
docker network create bybel_net
docker volume  create bybel_data

# 3. Start PostgreSQL (exposed on 127.0.0.1:8001)
docker compose up -d

# 4. Apply migrations
sqlx migrate run --source data/migrations

# 5. Seed the Bible data (translations, books, book_names, verses)
#    — not bundled in the repo

# 6. Build and run
cargo run --release --bin app
# Starting at http://0.0.0.0:8000
```

Example request once data is seeded:

```bash
curl 'http://localhost:8000/translations/KJV/books/JHN/chapters/3/verses/16'
curl 'http://localhost:8000/translations/KJV/search?search_text=in%20the%20beginning'
```

## What this project is meant to demonstrate

- Designing a Rust service around **trait boundaries** rather than concrete types, so the HTTP layer, business layer and persistence layer can be reasoned about (and replaced) independently.
- Using **SQLx with hand-written SQL** where it's the right tool — including Postgres-native features like generated `tsvector` columns and GIN indexes — instead of reaching for an ORM.
- Keeping the HTTP layer **thin**: extractors, validation, status-code mapping, DTOs, and nothing else.
- A **realistic async stack** (Tokio + Axum + SQLx) wired end-to-end with a clean composition root in `main.rs`.
