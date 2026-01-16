use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, Args, ValueEnum};
use lllv_core::{now_iso, generate_keypair_hex, Lllv, Metadata, Origin, delta};
use lllv_store::{LllvStore, SqliteStore, ListFilter};
use lllv_index::{build_index_pack, load_index_pack, query_text, save_index_pack, NormMode};
use lllv_formats::{ingest_from_openai};
use std::{fs, path::PathBuf};

#[derive(Parser)]
#[command(name = "lllv", version, about = "LogLine Live/Logical Vector — CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, ValueEnum)]
enum RemoteService { 
    #[value(name = "openai")]
    OpenAI 
}

#[derive(Clone, ValueEnum, Default)]
enum NarrativeSortKey {
    #[default]
    Timestamp,
    DeltaScore,
}

#[derive(Subcommand)]
enum Commands {
    Keygen(KeygenArgs),
    Ingest(IngestArgs),
    IngestRemote(IngestRemoteArgs),
    Verify(VerifyArgs),
    List(ListArgs),
    Show(ShowArgs),
    IndexBuild(IndexBuildArgs),
    QueryText(QueryTextArgs),
    Delta(DeltaArgs),
    Narrative(NarrativeArgs),
    Test,
}

#[derive(Args)]
struct KeygenArgs { 
    #[arg(long, default_value = "./keys")] 
    out: PathBuf 
}

#[derive(Args)]
struct IngestArgs {
    #[arg(long)] input: PathBuf,
    #[arg(long)] out: Option<PathBuf>,
    #[arg(long)] pubkey: Option<PathBuf>,
    #[arg(long)] seckey: Option<PathBuf>,
    #[arg(long, default_value_t = 384)] dim: usize,
    #[arg(long, default_value = "MiniLM-placeholder")] model: String,
    #[arg(long)] workflow: Option<String>,
    #[arg(long)] flow: Option<String>,
    #[arg(long)] span_id: Option<String>,
    #[arg(long)] user: Option<String>,
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
    #[arg(long, default_value_t = false)] no_store: bool,
}

#[derive(Args)]
struct IngestRemoteArgs {
    #[arg(long)] input: PathBuf,
    #[arg(long, value_enum)] service: RemoteService,
    #[arg(long, default_value = "text-embedding-3-small")] model: String,
    #[arg(long)] out: Option<PathBuf>,
    #[arg(long)] pubkey: Option<PathBuf>,
    #[arg(long)] seckey: Option<PathBuf>,
    #[arg(long)] workflow: Option<String>,
    #[arg(long)] flow: Option<String>,
    #[arg(long)] tags: Vec<String>,
    #[arg(long)] user: Option<String>,
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
    #[arg(long, default_value_t = false)] no_store: bool,
}

#[derive(Args)]
struct VerifyArgs { 
    #[arg(long)] input: PathBuf 
}

#[derive(Args)]
struct ListArgs {
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
    #[arg(long)] workflow: Option<String>,
    #[arg(long)] flow: Option<String>,
    #[arg(long, default_value_t = 50)] limit: usize,
    #[arg(long, default_value_t = 0)] offset: usize,
}

#[derive(Args)]
struct ShowArgs { 
    #[arg(long)] id: String, 
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
}

#[derive(Args)]
struct IndexBuildArgs {
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
    #[arg(long)] out: PathBuf,
    #[arg(long)] workflow: Option<String>,
    #[arg(long)] flow: Option<String>,
    #[arg(long)] dim: Option<usize>,
    #[arg(long, default_value = "l2")] norm: String,
    #[arg(long)] limit: Option<usize>,
}

#[derive(Args)]
struct QueryTextArgs {
    #[arg(long)] index: PathBuf,
    #[arg(long)] text: String,
    #[arg(long)] dim: usize,
    #[arg(long, default_value_t = 8)] topk: usize,
}

#[derive(Args)]
struct DeltaArgs {
    #[arg(long)] id1: String,
    #[arg(long)] id2: String,
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
}

#[derive(Args)]
struct NarrativeArgs {
    #[arg(long, default_value = "~/.logline/lllv.sqlite")] store: String,
    #[arg(long)] workflow: String,
    #[arg(long)] flow: Option<String>,
    #[arg(long, default_value_t = 100)] limit: usize,
    #[arg(long, value_enum, default_value_t = NarrativeSortKey::Timestamp)] sort_by: NarrativeSortKey,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok(); // Load .env file if present
    
    let cli = Cli::parse();
    match cli.command {
        Commands::Keygen(a) => cmd_keygen(a.out),
        Commands::Ingest(a) => cmd_ingest(a),
        Commands::IngestRemote(a) => cmd_ingest_remote(a).await,
        Commands::Verify(a) => cmd_verify(a.input),
        Commands::List(a) => cmd_list(a),
        Commands::Show(a) => cmd_show(a),
        Commands::IndexBuild(a) => cmd_index_build(a),
        Commands::QueryText(a) => cmd_query_text(a),
        Commands::Delta(a) => cmd_delta(a),
        Commands::Narrative(a) => cmd_narrative(a),
        Commands::Test => {
            println!("LogLine Live/Logical Vector CLI - Test OK");
            Ok(())
        }
    }
}

// Helper para abrir o store com suporte a criptografia
fn open_sqlite_store(path: &str) -> Result<SqliteStore> {
    let expanded = shellexpand::tilde(path).to_string();
    
    // Lê a chave de criptografia da variável de ambiente
    let key_hex = std::env::var("LLLV_ENCRYPTION_KEY").ok();
    
    if key_hex.is_some() {
        println!("Modo Seguro: usando chave de criptografia.");
    }

    SqliteStore::open(expanded, key_hex.as_deref())
}

fn cmd_keygen(out: PathBuf) -> Result<()> {
    fs::create_dir_all(&out)?;
    let (pk_hex, sk_hex) = generate_keypair_hex();
    fs::write(out.join("public.key"), pk_hex.as_bytes())?;
    fs::write(out.join("secret.key"), sk_hex.as_bytes())?;
    println!("Escrito: {}/public.key", out.display());
    println!("Escrito: {}/secret.key", out.display());
    Ok(())
}

fn cmd_ingest(args: IngestArgs) -> Result<()> {
    let text = fs::read_to_string(&args.input)?;
    let origin = Origin {
        file: Some(args.input.display().to_string()),
        span_id: args.span_id,
        line_range: None,
        timestamp: now_iso(),
        user: args.user,
    };
    let metadata = Metadata {
        workflow: args.workflow,
        flow: args.flow,
        chunk_type: None,
        language: None,
        tags: None,
        quality_score: None,
        quality_5d: None,
        training_weight: None,
    };
    let mut doc = Lllv::from_text(&text, origin, metadata, args.dim, &args.model);

    // Sign if keys provided
    if let (Some(pk_path), Some(sk_path)) = (args.pubkey.as_ref(), args.seckey.as_ref()) {
        let sk_hex = fs::read_to_string(sk_path)?;
        let pk_hex = fs::read_to_string(pk_path)?;
        let sk_hex_clean = sk_hex.trim().strip_prefix("ed25519:").unwrap_or(sk_hex.trim());
        let sk_bytes = hex::decode(sk_hex_clean)?;
        let sk_array: [u8; 32] = sk_bytes.try_into().map_err(|_| anyhow!("invalid secret key"))?;
        let signing_key = ed25519_dalek::SigningKey::from_bytes(&sk_array);
        doc.sign(&signing_key)?;
        doc.public_key = Some(pk_hex.trim().to_string());
    }

    if !args.no_store {
        let mut store = open_sqlite_store(&args.store)?;
        store.insert(&doc)?;
        println!("OK: inserido no store ({}). id={}", args.store, doc.vector_id);
    }

    if let Some(out_path) = args.out {
        fs::write(&out_path, serde_json::to_string_pretty(&doc)?)?;
        println!("Escrito: {}", out_path.display());
    }
    
    Ok(())
}

async fn cmd_ingest_remote(args: IngestRemoteArgs) -> Result<()> {
    let text = fs::read_to_string(&args.input)?;
    
    println!("Buscando embedding remoto...");
    let mut doc = match args.service {
        RemoteService::OpenAI => {
            let api_key = std::env::var("OPENAI_API_KEY")
                .map_err(|_| anyhow!("OPENAI_API_KEY não encontrada. Configure no .env ou como variável de ambiente."))?;
            
            println!("Usando OpenAI modelo '{}' (dim será detectada automaticamente)...", args.model);
            
            ingest_from_openai(
                &api_key,
                &text,
                &args.model,
                Some(args.input.display().to_string()),
                args.workflow.clone(),
                args.flow.clone(),
                if args.tags.is_empty() { None } else { Some(args.tags.clone()) },
                args.user.clone(),
            ).await?
        }
    };
    
    println!("Embedding recebido com dimensão {}.", doc.dim);

    // Sign if keys provided
    if let (Some(pk_path), Some(sk_path)) = (args.pubkey.as_ref(), args.seckey.as_ref()) {
        let sk_hex = fs::read_to_string(sk_path)?;
        let pk_hex = fs::read_to_string(pk_path)?;
        let sk_hex_clean = sk_hex.trim().strip_prefix("ed25519:").unwrap_or(sk_hex.trim());
        let sk_bytes = hex::decode(sk_hex_clean)?;
        let sk_array: [u8; 32] = sk_bytes.try_into().map_err(|_| anyhow!("invalid secret key"))?;
        let signing_key = ed25519_dalek::SigningKey::from_bytes(&sk_array);
        doc.sign(&signing_key)?;
        doc.public_key = Some(pk_hex.trim().to_string());
    }

    if !args.no_store {
        let mut store = open_sqlite_store(&args.store)?;
        store.insert(&doc)?;
        println!("OK: inserido no store ({}). id={}", args.store, doc.vector_id);
    }

    if let Some(out_path) = args.out {
        fs::write(&out_path, serde_json::to_string_pretty(&doc)?)?;
        println!("Escrito: {}", out_path.display());
    }
    
    Ok(())
}

fn cmd_verify(input: PathBuf) -> Result<()> {
    let data = fs::read_to_string(&input)?;
    let doc: Lllv = serde_json::from_str(&data)?;
    doc.verify()?;
    println!("OK: schema + assinatura válidos para {}", doc.vector_id);
    Ok(())
}

fn cmd_list(args: ListArgs) -> Result<()> {
    let store = open_sqlite_store(&args.store)?;
    let docs = store.list(ListFilter {
        workflow: args.workflow,
        flow: args.flow,
        limit: args.limit,
        offset: args.offset,
        ..Default::default()
    })?;
    
    for doc in docs {
        println!("{} | {} | wf={:?} | dim={} | {}", 
            doc.vector_id, 
            doc.content_hash, 
            doc.metadata.workflow.as_deref().unwrap_or("none"),
            doc.dim,
            doc.origin.timestamp
        );
    }
    Ok(())
}

fn cmd_show(args: ShowArgs) -> Result<()> {
    let store = open_sqlite_store(&args.store)?;
    let doc = store.get_by_id(&args.id)?.ok_or_else(|| anyhow!("not found: {}", args.id))?;
    println!("{}", serde_json::to_string_pretty(&doc)?);
    Ok(())
}

fn cmd_index_build(args: IndexBuildArgs) -> Result<()> {
    let norm = parse_norm(&args.norm)?;
    let store_path = shellexpand::tilde(&args.store).to_string();
    let pack = build_index_pack(
        store_path,
        args.dim,
        norm,
        args.workflow,
        args.flow,
        args.limit,
        None,
        None,
        None,
        None,
    )?;
    
    if pack.meta.count == 0 {
        return Err(anyhow!("nenhum vetor encontrado para indexar"));
    }
    
    save_index_pack(&pack, &args.out)?;
    println!("Index OK: {} itens | dim={} | norm={:?} -> {}", 
        pack.meta.count, 
        pack.meta.dim, 
        pack.meta.norm,
        args.out.display()
    );
    Ok(())
}

fn cmd_query_text(args: QueryTextArgs) -> Result<()> {
    let idx = load_index_pack(args.index)?;
    let results = query_text(&idx, &args.text, args.dim, args.topk)?;
    for (id, score) in results {
        println!("{}\t{:.4}", id, score);
    }
    Ok(())
}

fn cmd_delta(args: DeltaArgs) -> Result<()> {
    let store = open_sqlite_store(&args.store)?;

    let doc1 = store.get_by_id(&args.id1)?
        .ok_or_else(|| anyhow!("id1 não encontrado: {}", args.id1))?;
    
    let doc2 = store.get_by_id(&args.id2)?
        .ok_or_else(|| anyhow!("id2 não encontrado: {}", args.id2))?;
    
    let delta_result = delta::calculate_delta(&doc1, &doc2)?;

    println!("{}", serde_json::to_string_pretty(&delta_result)?);

    Ok(())
}

fn cmd_narrative(args: NarrativeArgs) -> Result<()> {
    let store = open_sqlite_store(&args.store)?;

    // 1. Busca todos os vetores relevantes, ordenados por tempo.
    let filter = ListFilter {
        workflow: Some(args.workflow.clone()),
        flow: args.flow,
        limit: 10000, // Um limite alto para capturar a história completa
        ..Default::default()
    };
    let mut vectors = store.list(filter)?;
    
    if vectors.len() < 2 {
        println!("A narrativa requer pelo menos 2 vetores no workflow '{}'.", args.workflow);
        return Ok(());
    }
    
    // Garante a ordenação cronológica ascendente
    vectors.sort_by(|a, b| a.origin.timestamp.cmp(&b.origin.timestamp));

    // Estrutura para armazenar cada passo da história
    struct NarrativeStep {
        timestamp: String,
        vector_id: String,
        user: Option<String>,
        delta: delta::Delta,
    }

    // 2. Calcula o delta entre cada passo consecutivo.
    let mut narrative_steps: Vec<NarrativeStep> = Vec::new();
    
    for i in 0..vectors.len() - 1 {
        let prev = &vectors[i];
        let current = &vectors[i + 1];
        
        // Calcula o delta
        if let Ok(delta_val) = delta::calculate_delta(prev, current) {
            narrative_steps.push(NarrativeStep {
                timestamp: current.origin.timestamp.clone(),
                vector_id: current.vector_id.clone(),
                user: current.origin.user.clone(),
                delta: delta_val,
            });
        }
    }

    // 3. Ordena os resultados conforme solicitado pelo usuário.
    match args.sort_by {
        NarrativeSortKey::Timestamp => {
            // Já está ordenado por tempo
        }
        NarrativeSortKey::DeltaScore => {
            // Ordena pela maior mudança (menor delta_score, pois score alto = similar)
            narrative_steps.sort_by(|a, b| {
                a.delta.delta_score.partial_cmp(&b.delta.delta_score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
    }
    
    // 4. Exibe a narrativa formatada.
    println!("\n--- Início da Narrativa (Workflow: {}) ---", args.workflow);
    println!("{:<30} | {:<20} | {:<12} | {:<12} | {:<8}", 
        "Timestamp", "Vector ID", "ΔS Score", "Sim. Cosseno", "Tempo(s)");
    println!("{}", "-".repeat(95));
    
    // Imprime o estado inicial
    let initial_vec = vectors.first().unwrap();
    println!("{:<30} | {:<20} | {:<12} | {:<12} | {:<8}", 
        initial_vec.origin.timestamp, 
        &initial_vec.vector_id[0..20.min(initial_vec.vector_id.len())], 
        "(inicial)", "-", "-");

    // Imprime os passos da narrativa
    for step in narrative_steps.iter().take(args.limit) {
        println!(
            "{:<30} | {:<20} | {:<12.4} | {:<12.4} | {:<8}",
            step.timestamp,
            &step.vector_id[0..20.min(step.vector_id.len())],
            step.delta.delta_score,
            step.delta.similarity_cosine,
            step.delta.time_diff_secs
        );
    }
    
    // Estatísticas resumidas
    if !narrative_steps.is_empty() {
        let avg_similarity: f32 = narrative_steps.iter()
            .map(|s| s.delta.similarity_cosine)
            .sum::<f32>() / narrative_steps.len() as f32;
        
        let max_change = narrative_steps.iter()
            .min_by(|a, b| a.delta.delta_score.partial_cmp(&b.delta.delta_score)
                .unwrap_or(std::cmp::Ordering::Equal))
            .unwrap();
            
        println!("\n📊 Estatísticas:");
        println!("  • Número de mudanças: {}", narrative_steps.len());
        println!("  • Similaridade média: {:.4}", avg_similarity);
        println!("  • Maior mudança: {} (score: {:.4})", 
            max_change.vector_id, max_change.delta.delta_score);
    }
    
    println!("--- Fim da Narrativa ---\n");

    Ok(())
}

fn parse_norm(s: &str) -> Result<NormMode> {
    match s.to_lowercase().as_str() {
        "l2" => Ok(NormMode::L2),
        "none" => Ok(NormMode::None),
        _ => Err(anyhow!("norm inválido: use l2|none")),
    }
}
