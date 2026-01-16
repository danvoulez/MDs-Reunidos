use anyhow::Result;
use axum::{extract::State, http::StatusCode, routing::{get, post}, Json, Router};
use clap::Parser;
use lllv_core::{now_iso, delta};
use lllv_store::{LllvStore, SqliteStore, ListFilter};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tower_http::cors::CorsLayer;
use tracing::{info, warn, Level};
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug, Clone)]
#[command(name="lllv_api", version, about="LogLine Vector API (com Otimizador)")]
struct Args {
    #[arg(long, default_value="~/.logline/lllv.sqlite")] 
    store: String,
    #[arg(long, default_value="0.0.0.0:8787")] 
    addr: String,
    
    /// Intervalo em segundos para rodar o otimizador. 0 desativa.
    #[arg(long, default_value_t = 3600)] // Roda a cada hora por padrão
    optimizer_interval_secs: u64,

    /// Remove vetores mais antigos que N dias. 0 desativa.
    #[arg(long, default_value_t = 90)]
    prune_older_than_days: i64,
}

#[derive(Clone)]
struct AppState {
    store_path: String,
}

#[derive(Serialize)] 
struct HealthResp { 
    ok: bool, 
    time: String, 
    message: String 
}

// Narrative response structures
#[derive(Serialize)]
struct NarrativeStepResponse {
    timestamp: String,
    vector_id: String,
    user: Option<String>,
    delta_score: f32,
    similarity_cosine: f32,
    time_diff_secs: i64,
}

#[derive(Serialize)]
struct NarrativeResponse {
    workflow: String,
    initial_state: InitialState,
    timeline: Vec<NarrativeStepResponse>,
}

#[derive(Serialize)]
struct InitialState {
    timestamp: String,
    vector_id: String,
}

#[derive(Deserialize)]
struct NarrativeRequest {
    workflow: String,
    flow: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_max_level(Level::INFO)
        .init();
    
    let args = Args::parse();
    info!("Iniciando lllv_api em {} com store {}", args.addr, args.store);

    // Spawn da task do otimizador se habilitado
    if args.optimizer_interval_secs > 0 {
        let store_path_for_task = shellexpand::tilde(&args.store).to_string();
        tokio::spawn(optimizer_task(
            store_path_for_task,
            args.optimizer_interval_secs,
            args.prune_older_than_days,
        ));
    }

    let state = AppState {
        store_path: shellexpand::tilde(&args.store).to_string(),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/narrative", post(narrative_handler))
        .layer(CorsLayer::permissive()) // Add CORS support
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&args.addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health(State(st): State<AppState>) -> Result<Json<HealthResp>, AppError> {
    Ok(Json(HealthResp { 
        ok: true, 
        time: now_iso(), 
        message: format!("LLLV API running with store: {}", st.store_path) 
    }))
}

async fn narrative_handler(
    State(st): State<AppState>,
    Json(req): Json<NarrativeRequest>,
) -> Result<Json<NarrativeResponse>, AppError> {
    let store = open_store(&st.store_path)?;

    // Busca todos os vetores relevantes, ordenados por tempo
    let filter = ListFilter {
        workflow: Some(req.workflow.clone()),
        flow: req.flow,
        limit: 10000, // Limite alto para capturar a história completa
        ..Default::default()
    };
    let mut vectors = store.list(filter)?;
    vectors.sort_by(|a, b| a.origin.timestamp.cmp(&b.origin.timestamp));

    if vectors.len() < 2 {
        return Err(AppError(
            StatusCode::NOT_FOUND,
            "A narrativa requer pelo menos 2 vetores no workflow.".into(),
        ));
    }
    
    let initial_state = InitialState {
        timestamp: vectors.first().unwrap().origin.timestamp.clone(),
        vector_id: vectors.first().unwrap().vector_id.clone(),
    };

    // Calcula os deltas entre cada passo
    let timeline: Vec<NarrativeStepResponse> = vectors
        .windows(2)
        .filter_map(|pair| {
            let prev = &pair[0];
            let current = &pair[1];
            
            delta::calculate_delta(prev, current).ok().map(|d| {
                NarrativeStepResponse {
                    timestamp: current.origin.timestamp.clone(),
                    vector_id: current.vector_id.clone(),
                    user: current.origin.user.clone(),
                    delta_score: d.delta_score,
                    similarity_cosine: d.similarity_cosine,
                    time_diff_secs: d.time_diff_secs,
                }
            })
        })
        .collect();
    
    Ok(Json(NarrativeResponse {
        workflow: req.workflow,
        initial_state,
        timeline,
    }))
}

// Função da task do otimizador
async fn optimizer_task(store_path: String, interval_secs: u64, prune_days: i64) {
    info!(
        "Otimizador ativado. Rodando a cada {} segundos. Pruning de vetores com mais de {} dias.",
        interval_secs, prune_days
    );
    let mut interval = tokio::time::interval(Duration::from_secs(interval_secs));

    loop {
        interval.tick().await;
        info!("Otimizador: iniciando ciclo de manutenção...");

        match open_store(&store_path) {
            Ok(mut store) => {
                // Garbage Collect
                match store.gc_dedup_by_content_hash() {
                    Ok(removed) => {
                        if removed > 0 {
                            info!("Otimizador: GC removeu {} duplicados.", removed);
                        }
                    }
                    Err(e) => warn!("Otimizador: erro durante o GC: {}", e),
                }

                // Pruning por idade
                if prune_days > 0 {
                    match store.prune_older_than_days(prune_days) {
                        Ok(removed) => {
                            if removed > 0 {
                                info!("Otimizador: Pruning removeu {} vetores antigos.", removed);
                            }
                        }
                        Err(e) => warn!("Otimizador: erro durante o pruning: {}", e),
                    }
                }
            }
            Err(e) => {
                warn!("Otimizador: não foi possível abrir o store: {}", e);
            }
        }
        info!("Otimizador: ciclo de manutenção concluído.");
    }
}

fn open_store(path: &str) -> Result<SqliteStore> {
    let expanded = shellexpand::tilde(path).to_string();
    
    // Lê a chave de criptografia da variável de ambiente
    let key_hex = std::env::var("LLLV_ENCRYPTION_KEY").ok();
    
    if key_hex.is_some() {
        info!("Modo Seguro: usando chave de criptografia.");
    }

    SqliteStore::open(expanded, key_hex.as_deref())
}

// Simple error handling
struct AppError(StatusCode, String);
impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (self.0, Json(serde_json::json!({"error": self.1}))).into_response()
    }
}
impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(err: E) -> Self {
        AppError(StatusCode::INTERNAL_SERVER_ERROR, err.into().to_string())
    }
}
