use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, Args};
use lllv_core::{now_iso, generate_keypair_hex};
use lllv_store::{LllvStore, SqliteStore};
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
    Test,
}

#[derive(Args)]
struct KeygenArgs { 
    #[arg(long, default_value = "./keys")] 
    out: PathBuf 
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Keygen(a) => cmd_keygen(a.out),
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
    println!("Keys written to: {}/public.key and {}/secret.key", out.display(), out.display());
    Ok(())
}
