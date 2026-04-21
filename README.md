# dbase

A Rust workspace for the RFB (Receita Federal do Brasil) data sync system.

## Overview

- **Task Scheduler Service**: Pluggable task/job system with cron intervals
- **HTTP API Service**: REST API to serve data from SQLite
- **RFB Sync Task**: Polls RFB WebDAV, syncs company/branch data to SQLite
- **Debugging**: All projects debuggable via standard Rust tooling
- **Testing**: Unit + integration tests per project

## Tech Stack

| Component          | Choice                       |
| ------------------ | ---------------------------- |
| Async Runtime      | Tokio 1.52                   |
| Web Framework      | Axum 0.8                     |
| Archive Processing | zip crate                    |
| Database           | SQLite (rusqlite + r2d2)     |
| Serialization      | serde + serde_json           |
| CLI/Config         | clap 4                       |
| Cron Scheduling    | cron 0.15                    |
| Observability      | tracing + tracing-subscriber |

## Workspace Structure

```
dbase/
├── Cargo.toml                    # Workspace root
├── rust-toolchain.toml            # Rust 1.88 toolchain
├── config.toml                   # Default scheduler config
├── .cargo/config.toml            # Build configurations
├── runarchive/                   # Symlink to runarchive crate
└── crates/
    ├── shared/                   # Common types, error handling, config
    │   └── src/
    │       ├── lib.rs
    │       ├── config.rs         # Config loading, init_logging
    │       ├── error.rs         # Error types
    │       └── models.rs        # Shared models
    ├── scheduler/               # Task scheduler with cron
    │   └── src/
    │       ├── lib.rs
    │       ├── main.rs          # Binary entry point
    │       ├── config.rs        # Scheduler config
    │       ├── task.rs          # Task trait + TaskContext
    │       └── runner.rs       # Task runner
    ├── tasks/                  # Task implementations
    │   └── src/
    │       ├── lib.rs
    │       └── rfb/
    │           ├── mod.rs       # RfbSyncTask
    │           ├── config.rs   # RFB config
    │           ├── client.rs    # WebDAV client
    │           ├── parser.rs    # CSV parser (latin-1, pt-BR)
    │           └── processor.rs # ZIP processor
    ├── runarchive/             # Database management
    │   └── src/
    │       ├── lib.rs
    │       ├── scheduler/       # Tracking DB
    │       │   ├── mod.rs
    │       │   └── schema.sql
    │       └── companies/      # RFB data DB
    │           ├── mod.rs
    │           └── schema.sql
    └── api/                    # REST API service
        └── src/
            ├── lib.rs
            ├── main.rs         # Binary entry point
            ├── config.rs      # API config
            └── routes/
                └── mod.rs   # API routes
```

## Prerequisites

- Rust 1.94+
- Cargo (included with Rust)

## Development

### Check Build

```bash
cargo check
```

### Build

```bash
cargo build
```

### Run Tests

```bash
cargo test
```

### Format

```bash
cargo fmt
```

### Lint

```bash
cargo clippy
```

## Running

### Scheduler

```bash
cargo run -p scheduler
# or
cargo run --bin scheduler
```

With custom config:

```bash
cargo run -p scheduler -- --config custom.toml
```

### API

```bash
cargo run -p api
# or
cargo run --bin api
```

With custom config:

```bash
cargo run -p api -- --config custom.toml
```

## Configuration

### Scheduler

```toml
[scheduler]
log_level = "info"

[[scheduler.tasks]]
name = "rfb_sync"
enabled = true
cron = "0 0 1 * *"  # Monthly at midnight

[scheduler.tasks.config]
webdav_base = "webdav://arquivos.receitafederal.gov.br/public.php/webdav"
webdav_username = "YOUR_USERNAME"
target_months_ago = 1
```

### API

```toml
host = "127.0.0.1"
port = 3000
scheduler_db = "data/scheduler.db"
companies_db = "data/companies.db"
```

## API Endpoints

```
GET  /health                     # Health check
GET  /api/companies             # List companies (paginated)
GET  /api/companies/:id         # Get company by CNPJ
GET  /api/companies/search      # Search by name
GET  /api/cycles               # List update cycles
GET  /api/cycles/:id/files     # Files in a cycle
```

## Database Schemas

### Tracking DB (scheduler)

- `update_cycles`: Month directories processed
- `archive_files`: ZIP files tracked per cycle

### Companies DB (RFB data)

- `companies`: Company master data
- `branches`: Establishment/branch data
- `stakeholders`: Company partners
- `simples_status`: SIMPLES/MEI status
- `economic_activities`: CNAE codes
- `cities`: City codes
- `countries`: Country codes
- `legal_natures`: Legal nature codes
- `qualifications`: Partner qualification codes
- `reasons`: Status reason codes

## Monitoring

Set `ENVIRONMENT=production` for JSON logging to `/var/log/dbase/`.

```bash
ENVIRONMENT=production cargo run -p scheduler
```

Log level controlled via `RUST_LOG`:

```bash
RUST_LOG=debug cargo run -p scheduler
```

## License

ISC
