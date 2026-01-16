use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, Args};
use lllv_core::{now_iso, generate_keypair_hex, Lllv, Metadata, Origin};
use lllv_store::{LllvStore, SqliteStore, ListFilter};
use lllv_formats::{ingest_from_openai};
use sha2::Digest;
use lllv_index::{build_index_pack, load_index_pack, query_text, save_index_pack, NormMode};
use std::{fs, path::PathBuf};

#[derive(Parser)]
#[command(name = "lllv", version, about = "LogLine Live/Logical Vector — CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Keygen(KeygenArgs),
    Ingest(IngestArgs),
    Verify(VerifyArgs),
    List(ListArgs),
    Show(ShowArgs),
    IndexBuild(IndexBuildArgs),
    QueryText(QueryTextArgs),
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

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    dotenvy::dotenv().ok();
    match cli.command {
        Commands::Keygen(a) => cmd_keygen(a.out),
        Commands::Ingest(a) => cmd_ingest(a),
        Commands::Verify(a) => cmd_verify(a.input),
        Commands::List(a) => cmd_list(a),
        Commands::Show(a) => cmd_show(a),
        Commands::IndexBuild(a) => cmd_index_build(a),
        Commands::QueryText(a) => cmd_query_text(a),
        Commands::Test => {
            println!("LogLine Live/Logical Vector CLI - Test OK");
            Ok(())
        }
    }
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
        let store_path = shellexpand::tilde(&args.store).to_string();
        let mut store = SqliteStore::open(store_path)?;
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
    let store_path = shellexpand::tilde(&args.store).to_string();
    let store = SqliteStore::open(store_path)?;
    let docs = store.list(ListFilter {
        workflow: args.workflow,
        flow: args.flow,
        limit: args.limit,
        offset: args.offset,
        ..Default::default()
    })?;
    
    for doc in docs {
        println!("{} | {} | wf={:?} | {}", 
            doc.vector_id, 
            doc.content_hash, 
            doc.metadata.workflow.as_deref().unwrap_or("none"),
            doc.origin.timestamp
        );
    }
    Ok(())
}

fn cmd_show(args: ShowArgs) -> Result<()> {
    let store_path = shellexpand::tilde(&args.store).to_string();
    let store = SqliteStore::open(store_path)?;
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

fn parse_norm(s: &str) -> Result<NormMode> {
    match s.to_lowercase().as_str() {
        "l2" => Ok(NormMode::L2),
        "none" => Ok(NormMode::None),
        _ => Err(anyhow!("norm inválido: use l2|none")),
    }
}