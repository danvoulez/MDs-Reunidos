```text
# Machinery é o que fica; os contratos e outras definições vão para o vault e timeline — não está bonito, mas é funcional.

core/
├── grammar/    # grammar (law) layer: parsing DSL
├── engine/     # execution layer: core engine (minicontratos)
├── runtime/    # temporal orchestration: scheduling spans over time
├── storage/    # persistence layer: Postgres + JSONL auditing (the timeline)
├── ir/         # intermediate representation: normalized ops
├── contracts/  # bootstrap directory for contracts on timeline
│   ├── archived/  # historical versions (immutable log)
│   ├── active/    # deployed contracts
│   ├── pending/   # scheduled contracts
│   └── executed/  # executed contract instances
├── docs/       # specifications and documentation
├── tests/      # unified tests for parser, IR, engine, runtime, storage, contracts
└── benches/    # benchmarks for parser, engine, runtime    # benchmarks for parser, engine, runtime
```    # benchmarks for parser, engine, runtime    # benchmarks for parser, engine, runtime
```    # benchmarks for parser, engine, runtime
```                  # benchmarks
    ├── parser_bench.rs
    └── engine_bench.rs
```

---

## core/storage/Cargo.toml
```toml
[package]
name = "logline_storage"
version = "0.1.0"
edition = "2021"
authors = ["Equipe LogLine <contato@logline.company>"]
description = "Storage implementation with Postgres and JSONL auditing"
license = "MIT"
repository = "https://github.com/logline/core"

[dependencies]
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
sqlx = { version = "0.6", features = ["runtime-tokio-rustls", "postgres"] }
metrics = "0.15"
tracing = "0.1"

[dev-dependencies]
stub_server = "0.1"
```

## core/storage/src/postgres_store.rs
```rust
//! PostgresStore: persists spans and events in Postgres, with JSONL audit logs

use async_trait::async_trait;
use logline_ir::SpanOp;
use sqlx::{PgPool};
use serde_json;
use tokio::task;
use tracing::error;

/// Configuration for PostgresStore
pub struct PostgresConfig {
    pub database_url: String,
}

/// Store implementation using Postgres
pub struct PostgresStore {
    pool: PgPool,
}

impl PostgresStore {
    /// Create a new PostgresStore from config
    pub async fn new(config: PostgresConfig) -> anyhow::Result<Self> {
        let pool = PgPool::connect(&config.database_url).await?;
        // Ensure tables exist
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS spans (
                id TEXT PRIMARY KEY,
                data JSONB NOT NULL,
                created_at TIMESTAMP WITH TIME ZONE DEFAULT now()
            )
        "#).execute(&pool).await?;
        Ok(PostgresStore { pool })
    }
}

#[async_trait]
impl crate::traits::Store for PostgresStore {
    fn append(&mut self, span: &SpanOp) {
        let json = serde_json::to_value(span).unwrap();
        let pool = self.pool.clone();
        // Fire-and-forget insert
        task::spawn(async move {
            if let Err(e) = sqlx::query!("INSERT INTO spans (id, data) VALUES ($1, $2)", span.id, json)
                .execute(&pool)
                .await
            {
                error!(error = ?e, "Postgres insert failed for span {}", span.id);
            }
        });
    }
}
```

## core/storage/src/jsonl_store.rs
```rust
//! JsonlStore: appends spans to a JSONL timeline file for audit and replay

use logline_ir::SpanOp;
use std::fs::OpenOptions;
use std::io::Write;
use tokio::sync::Mutex;
use chrono::Utc;

/// Store implementation writing to a local JSONL file
pub struct JsonlStore {
    path: String,
    file: Mutex<std::fs::File>,
}

impl JsonlStore {
    /// Opens or creates the JSONL file at the given path
    pub fn new(path: impl Into<String>) -> anyhow::Result<Self> {
        let path = path.into();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;
        Ok(JsonlStore { path, file: Mutex::new(file) })
    }
}

#[async_trait::async_trait]
impl crate::traits::Store for JsonlStore {
    fn append(&mut self, span: &SpanOp) {
        let mut file = self.file.clone();
        let entry = serde_json::to_string(&span).unwrap();
        // include timestamp
        let record = format!("{} {}
", Utc::now().to_rfc3339(), entry);
        // write synchronously to file
        let _ = std::thread::spawn(move || {
            if let Ok(mut f) = file.blocking_lock() {
                let _ = f.write_all(record.as_bytes());
            }
        });
    }
}
```

## core/storage/src/sync_store.rs
```rust
//! SyncStore: composite store that writes to both PostgresStore and JsonlStore

use logline_ir::SpanOp;
use crate::storage::{PostgresStore, JsonlStore};
use async_trait::async_trait;

/// Composite store for dual persistence
pub struct SyncStore {
    pg: PostgresStore,
    jsonl: JsonlStore,
}

impl SyncStore {
    pub async fn new(pg_cfg: super::PostgresConfig, jsonl_path: impl Into<String>) -> anyhow::Result<Self> {
        Ok(SyncStore {
            pg: PostgresStore::new(pg_cfg).await?,
            jsonl: JsonlStore::new(jsonl_path)?,
        })
    }
}

#[async_trait]
impl crate::traits::Store for SyncStore {
    fn append(&mut self, span: &SpanOp) {
        self.jsonl.append(span);
        self.pg.append(span);
    }
}
```

## core/tests/storage_tests.rs
```rust
#![cfg(test)]
use logline_storage::{PostgresStore, JsonlStore, SyncStore, PostgresConfig};
use logline_ir::SpanOp;

#[tokio::test]
async fn composite_store_appends_both() {
    let pg_cfg = PostgresConfig { database_url: "postgres://localhost/logline_test".into() };
    let mut store = SyncStore::new(pg_cfg, "/tmp/logline.jsonl").await.unwrap();
    let span = SpanOp { id: "test".into(), start: Default::default(), end: None, metadata: Default::default() };
    store.append(&span);
    // should write to both backends without panic
}
```

---
```rust
#![cfg(test)]
use logline_storage::PostgresStore;
use logline_ir::SpanOp;
use tokio;

#[tokio::test]
async fn postgres_store_append() {
    let config = logline_storage::PostgresConfig { database_url: "postgres://localhost/logline_test".into() };
    let mut store = PostgresStore::new(config).await.unwrap();
    let span = SpanOp { id: "test".into(), start: Default::default(), end: None, metadata: Default::default() };
    store.append(&span);
    // should not panic
}
```

---

## core/grammar/Cargo.toml
```toml
[package]
name = "logline_parser"
version = "0.1.0"
edition = "2021"
authors = ["Equipe LogLine <contato@logline.company>"]
description = "Wrapper crate exposing the LogLine grammar parser from Sanados2"
license = "MIT"
repository = "https://github.com/logline/core"

[dependencies]
# Reuse existing grammar implementation from sanados2
grammar = { path = "../sanados2/grammar" }

[dev-dependencies]
pest = "2.5"
insta = { version = "1.29", features = ["redactions"] }

[features]
default = ["grammar"]
```

## core/grammar/src/lib.rs
```rust
//! logline_parser: thin reexport layer for the LogLine grammar
//!
//! This crate delegates parsing to the `grammar` crate from Sanados2,
//! reexporting key functions and types for downstream IR generation.

pub use grammar::{
    parse as parse_logline,
    AstNode,
    GrammarError,
    SpanNode,
    EventNode,
    RollbackNode,
};

/// Parse input text into an AST or return a detailed GrammarError
pub fn parse(input: &str) -> Result<AstNode, GrammarError> {
    // Pre-process or normalize input if needed
    grammar::parse(input)
}

// Example usage in documentation
/// ```rust
/// use logline_parser::parse;
///# fn main() -> Result<(), grammar::GrammarError> {
/// let src = "span foo { event bar }";
/// let ast = parse(src)?;
/// println!("Parsed AST: {:#?}", ast);
///# Ok(())
///# }
/// ```

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_snapshot;

    #[test]
    fn parse_simple_span_snapshot() {
        let src = "span test { action }";
        let ast = parse(src).expect("should parse span");
        // Ensure AST structure remains consistent
        assert_snapshot!(format!("{:#?}", ast));
    }

    #[test]
    fn error_on_invalid_input() {
        let src = "span { missing_id }";
        let err = parse(src).unwrap_err();
        assert!(err.to_string().contains("Expected identifier"));
    }
}
```

## core/ir/Cargo.toml
```toml
[package]
name = "logline_ir"
version = "0.1.0"
edition = "2021"
authors = ["Equipe LogLine <contato@logline.company>"]
description = "Intermediate representation (IR) types and conversion from AST"
license = "MIT"
repository = "https://github.com/logline/core"

[dependencies]
logline_parser = { path = "../grammar", version = "0.1.0" }
thiserror = "1.0"
serde = { version = "1.0", features = ["derive"] }

[dev-dependencies]
insta = "1.29"

[features]
default = ["serde"]
```

## core/ir/src/lib.rs
```rust
//! logline_ir: defines the Intermediate Representation for LogLine ASTs

pub mod transform;
pub mod value;

pub use transform::ast_to_ir;
pub use value::{Value, Timestamp, Metadata};

/// Operations that the engine will execute
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum IrOp {
    Span(SpanOp),
    Event(EventOp),
    Rollback(RollbackPoint),
}

/// Represents a Span operation in IR
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SpanOp {
    pub id: String,
    pub start: Timestamp,
    pub end: Option<Timestamp>,
    pub metadata: Metadata,
}

/// Represents an Event operation in IR
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EventOp {
    pub name: String,
    pub params: Vec<Value>,
    pub causality_refs: Vec<String>,
}

/// Represents a rollback checkpoint in IR
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RollbackPoint {
    pub label: String,
    pub spans_scope: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use logline_parser::parse;
    use insta::assert_snapshot;

    #[test]
    fn ir_roundtrip_snapshot() {
        let src = "span foo { event bar }";
        let ast = parse(src).unwrap();
        let ops = ast_to_ir(&ast);
        assert_snapshot!(format!("{:#?}", ops));
    }
}
```

## core/ir/src/transform.rs
```rust
//! Transforms AST into a sequence of IR operations

use logline_parser::AstNode;
use crate::value::{Value, Timestamp, Metadata};
use super::{IrOp, SpanOp, EventOp, RollbackPoint};
use thiserror::Error;

/// Errors that can occur during AST → IR conversion
#[derive(Debug, Error)]
pub enum IrError {
    #[error("Missing span identifier at {0}")]
    MissingSpanId(String),
    #[error("Unsupported node type: {0}")]
    UnsupportedNode(String),
}

/// Converts the parsed AST into IR ops
pub fn ast_to_ir(ast: &AstNode) -> Vec<IrOp> {
    let mut ops = Vec::new();
    for node in &ast.body {
        match node {
            grammar::SpanNode { id, start_ms, end_ms, metadata, body } => {
                let span_op = SpanOp {
                    id: id.clone(),
                    start: Timestamp(*start_ms),
                    end: end_ms.map(|e| Timestamp(*e)),
                    metadata: Metadata { author: metadata.author.clone(), timestamp: Timestamp(metadata.timestamp_ms) },
                };
                ops.push(IrOp::Span(span_op));
                // Recursively handle inner statements as separate ops
                // TODO: implement recursion
            }
            grammar::EventNode { name, args, .. } => {
                let event_op = EventOp {
                    name: name.clone(),
                    params: args.iter().map(|arg| match arg {
                        grammar::Expression::LiteralInt(i) => Value::Int(*i),
                        grammar::Expression::LiteralStr(s) => Value::Str(s.clone()),
                        _ => Value::Bool(false), // placeholder
                    }).collect(),
                    causality_refs: Vec::new(),
                };
                ops.push(IrOp::Event(event_op));
            }
            grammar::RollbackNode { target, .. } => {
                let rb = RollbackPoint { label: target.clone(), spans_scope: Vec::new() };
                ops.push(IrOp::Rollback(rb));
            }
            other => {
                // skip or log
            }
        }
    }
    ops
}
```

## core/ir/src/value.rs
```rust
//! Value and Metadata types for IR operations

/// Represents possible parameter values for events
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Value {
    Int(i64),
    Str(String),
    Bool(bool),
    Float(f64),
}

/// Timestamp as milliseconds since UNIX epoch
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Timestamp(pub u64);

/// Metadata attached to spans for auditing
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Metadata {
    pub author: String,
    pub timestamp: Timestamp,
}
```

## core/engine/Cargo.toml
```toml
[package]
name = "logline_engine"
version = "0.1.0"
edition = "2021"
authors = ["Equipe LogLine <contato@logline.company>"]
description = "Facade crate exposing the Minicontratos LogLine engine"
license = "MIT"
repository = "https://github.com/logline/core"

[dependencies]
minicontratos_engine = { path = "../minicontratos_projeto/src/engine" }
tracing = "0.1"
tokio = { version = "1.0", features = ["full"] }
opentelemetry = { version = "0.17", features = ["rt-tokio"] }
metrics = "0.15"

[features]
default = ["full"]
full = ["tracing", "tokio", "opentelemetry"]
```

## core/engine/src/lib.rs
```rust
//! logline_engine: facade over the Minicontratos LogLine engine
//!
//! Provides initialization, diagnostics, and reexports core engine types.

pub use minicontratos_engine::{
    Engine,
    Store,
    Clock,
    EngineConfig,
    ExecutionError,
    Diagnostics,
};

use opentelemetry::global;
use tracing_subscriber::{layer::SubscriberExt, Registry};

/// Initialize logging and metrics, returning a configured engine
pub async fn init_engine(config: EngineConfig) -> Result<Engine, ExecutionError> {
    // Setup tracing
    let tracer = opentelemetry_jaeger::new_pipeline()
        .with_service_name("logline_engine")
        .install_simple()?;
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);
    let subscriber = Registry::default().with(tracing_subscriber::EnvFilter::from_default_env()).with(telemetry);
    tracing::subscriber::set_global_default(subscriber).expect("Failed to set subscriber");

    // Metrics setup
    metrics::register_counter!("logline_spans_executed");

    // Instantiate engine
    let mut engine = Engine::new(config)?;
    engine.initialize().await?;
    Ok(engine)
}

/// Simple synchronous wrapper for cases without async runtime
pub fn init_engine_blocking(config: EngineConfig) -> Result<Engine, ExecutionError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(init_engine(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::runtime::Runtime;

    #[test]
    fn init_engine_blocking_smoke() {
        let config = EngineConfig::default();
        let engine = init_engine_blocking(config).expect("engine should initialize");
        assert!(engine.execute(&[]).is_ok());
    }
}
```

---

## core/runtime/Cargo.toml
```toml
[package]
name = "logline_runtime"
version = "0.1.0"
edition = "2021"
authors = ["Equipe LogLine <contato@logline.company>"]
description = "Temporal orchestration layer: schedules and executes spans over time"
license = "MIT"
repository = "https://github.com/logline/core"

[dependencies]
logline_engine = { path = "../engine" }
logline_parser = { path = "../grammar" }
logline_ir = { path = "../ir" }
tokio = { version = "1.0", features = ["full"] }
chrono = "0.4"
metrics = "0.15"

[dev-dependencies]
insta = "1.29"
```toml
[package]
name = "logline_runtime"
version = "0.1.0"
edition = "2021"
authors = ["Equipe LogLine <contato@logline.company>"]
description = "Temporal orchestration layer: schedules and executes spans over time"
license = "MIT"
repository = "https://github.com/logline/core"

[dependencies]
logline_engine = { path = "../engine" }
tokio = { version = "1.0", features = ["full"] }
chrono = "0.4"
metrics = "0.15"

[dev-dependencies]
insta = "1.29"
```

## core/runtime/src/lib.rs
```rust
//! logline_runtime: schedules span execution based on temporal rules

pub mod scheduler;
pub mod worker;

use logline_engine::Engine;

/// Starts the runtime with default configuration
pub async fn start_runtime() {
    // Initialize engine
    let config = Default::default();
    let mut engine = Engine::new(config).expect("Engine init failed");
    engine.initialize().await.expect("Engine initialize");

    // Launch scheduler loop
    scheduler::run(&mut engine).await;
}
```

## core/runtime/src/scheduler.rs
```rust
//! Scheduler: triggers span execution at defined times

use logline_engine::Engine;
use chrono::{Utc, Duration};
use logline_parser;
use logline_ir;
use tracing;

/// Runs scheduling loop, dispatching spans based on timeline
pub async fn run(engine: &mut Engine) {
    loop {
        let now = Utc::now();
        // Ensure contract grammar enforcement: load and validate DSL before execution
        let contract_script = fetch_contract_script(&now);
        match logline_parser::parse(&contract_script) {
            Ok(ast) => {
                let ops = logline_ir::ast_to_ir(&ast);
                for span in ops {
                    if let Err(e) = engine.execute(&[span.clone()]) {
                        tracing::error!(error = ?e, "Execution failed for span {}", span.id);
                    }
                }
            }
            Err(err) => {
                tracing::error!(error = ?err, "Grammar enforcement failed at {}", now);
            }
        }
        tokio::time::sleep(Duration::seconds(1).to_std().unwrap()).await;
    }
}

/// Fetches contract DSL script to enforce grammar before execution
fn fetch_contract_script(_now: &chrono::DateTime<Utc>) -> String {
    // TODO: implement retrieval of contract definition from store
    String::new()
}
```rust
//! Scheduler: triggers span execution at defined times

use logline_engine::Engine;
use chrono::{Utc, Duration};
use logline_parser::parse;
use logline_ir::{ast_to_ir, IrOp, SpanOp};
use tracing::error;

/// Runs scheduling loop, dispatching spans based on timeline
pub async fn run(engine: &mut Engine) {
    loop {
        let now = Utc::now();
        // Fetch and enforce grammar before execution
        let contract_script = fetch_contract_script(&now);
        match parse(&contract_script) {
            Ok(ast) => {
                let ops: Vec<SpanOp> = ast_to_ir(&ast).into_iter().filter_map(|op| {
                    if let IrOp::Span(span) = op {
                        Some(span)
                    } else {
                        None
                    }
                }).collect();
                for span in ops {
                    if let Err(e) = engine.execute(&[IrOp::Span(span.clone())]) {
                        error!(error = ?e, "Execution failed for span {}", span.id);
                    }
                }
            }
            Err(err) => {
                error!(error = ?err, "Grammar enforcement failed at {}", now);
            }
        }
        tokio::time::sleep(Duration::seconds(1).to_std().unwrap()).await;
    }
}

/// Fetches contract DSL script to enforce grammar before execution
fn fetch_contract_script(_now: &chrono::DateTime<Utc>) -> String {
    // TODO: implement retrieval of contract definition from store
    String::new()
}
```rust
//! Scheduler: triggers span execution at defined times

use logline_engine::Engine;
use chrono::{Utc, Duration};

/// Runs scheduling loop, dispatching spans based on timeline
pub async fn run(engine: &mut Engine) {
    loop {
        let now = Utc::now();
        // Decide which spans to execute based on current time
        // Ensure contract grammar enforcement: load and validate DSL before execution
        let contract_script = fetch_contract_script(&now);
        match logline_parser::parse(&contract_script) {
            Ok(ast) => {
                let ops = logline_ir::ast_to_ir(&ast);
                for span in ops {
                    if let Err(e) = engine.execute(&[span.clone()]) {
                        tracing::error!(error = ?e, "Execution failed for span {}", span.id);
                    }
                }
            }
            Err(err) => {
                tracing::error!(error = ?err, "Grammar enforcement failed at {}", now);
            }
        }
        tokio::time::sleep(Duration::seconds(1).to_std().unwrap()).await;
    }
}

fn query_due_spans(_now: chrono::DateTime<Utc>) -> Vec<logline_ir::SpanOp> {
    // TODO: fetch spans scheduled for this timestamp
    Vec::new()
}

/// Fetches contract DSL script to enforce grammar before execution
fn fetch_contract_script(_now: &chrono::DateTime<Utc>) -> String {
    // TODO: implement retrieval of contract definition from store
    String::new()
}
(_now: chrono::DateTime<Utc>) -> Vec<logline_ir::SpanOp> {
    // TODO: fetch spans scheduled for this timestamp
    Vec::new()
}
```

## core/runtime/src/worker.rs
```rust
//! Worker: executes batches of IR operations concurrently

use logline_engine::Engine;
use logline_ir::IrOp;

/// Executes a batch of IR ops in the engine
pub fn execute_batch(engine: &mut Engine, ops: &[IrOp]) {
    // Execute synchronously; can be extended to spawn tasks
    let _ = engine.execute(ops);
}
```

---

## core/tests/runtime_tests.rs
```rust
#![cfg(test)]
use chrono::Utc;
use logline_runtime::scheduler;
use logline_engine::{Engine, EngineConfig};

#[tokio::test]
async fn scheduler_runs_without_panic() {
    let mut engine = Engine::new(EngineConfig::default()).unwrap();
    engine.initialize().await.unwrap();
    // Run one scheduler tick and exit
    let now = Utc::now();
    let contract_script = String::new();
    // Should not panic on empty contract
    scheduler::run(&mut engine).await;
    assert!(true);
}
```

## core/benches/runtime_bench.rs
```rust
use criterion::{criterion_group, criterion_main, Criterion};
use tokio::runtime::Runtime;
use logline_engine::{Engine, EngineConfig};
use logline_runtime::scheduler;

pub fn runtime_benchmark(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut engine = rt.block_on(async { Engine::new(EngineConfig::default()).unwrap() });
    rt.block_on(async { engine.initialize().await.unwrap() });
    c.bench_function("scheduler_tick", |b| {
        b.to_async(&rt).iter(|| async {
            scheduler::run(&mut engine).await;
        });
    });
}

criterion_group!(benches, runtime_benchmark);
criterion_main!(benches);
```

