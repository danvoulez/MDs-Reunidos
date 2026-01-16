// lllv/tests/test_cli_integration.rs

use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;
use tempfile::tempdir;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn test_full_lifecycle() -> TestResult {
    // 1. SETUP: Cria um diretório temporário para todos os artefatos do teste.
    let temp_dir = tempdir()?;
    let store_path = temp_dir.path().join("test.sqlite");
    let keys_path = temp_dir.path().join("keys");
    let input_path = temp_dir.path().join("document.txt");
    let index_path = temp_dir.path().join("test.lllv.index");
    let ingest_out_path = temp_dir.path().join("doc.lllv.json");

    fs::write(&input_path, "Este é um documento sobre LogLine e vetores computáveis.")?;
    
    // Pega o caminho para o nosso binário `lllv`
    let mut cmd = Command::cargo_bin("lllv")?;

    // 2. KEYGEN: Gera as chaves de assinatura.
    cmd.arg("keygen")
       .arg("--out")
       .arg(&keys_path);
    cmd.assert().success().stdout(predicate::str::contains("Escrito"));

    // 3. INGEST: Ingerir o documento, assinando-o.
    Command::cargo_bin("lllv")?
        .arg("ingest")
        .arg("--input").arg(&input_path)
        .arg("--store").arg(&store_path)
        .arg("--pubkey").arg(keys_path.join("public.key"))
        .arg("--seckey").arg(keys_path.join("secret.key"))
        .arg("--workflow").arg("docs")
        .arg("--out").arg(&ingest_out_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("inserido no store"));

    // 4. VERIFY: Verifica a integridade e assinatura do arquivo gerado.
    Command::cargo_bin("lllv")?
        .arg("verify")
        .arg("--input").arg(&ingest_out_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("schema + assinatura válidos"));

    // 5. LIST: Lista o conteúdo do store para confirmar a inserção.
    Command::cargo_bin("lllv")?
        .arg("list")
        .arg("--store").arg(&store_path)
        .arg("--workflow").arg("docs")
        .assert()
        .success()
        .stdout(predicate::str::contains("vector:"));

    // 6. INDEX-BUILD: Cria um índice a partir do store.
    Command::cargo_bin("lllv")?
        .arg("index-build")
        .arg("--store").arg(&store_path)
        .arg("--out").arg(&index_path)
        .arg("--dim").arg("384")
        .arg("--norm").arg("l2")
        .assert()
        .success()
        .stdout(predicate::str::contains("Index OK"));

    // 7. QUERY-TEXT: Faz uma consulta vetorial e verifica se retorna um resultado.
    Command::cargo_bin("lllv")?
        .arg("query-text")
        .arg("--index").arg(&index_path)
        .arg("--text").arg("o que são vetores?")
        .arg("--dim").arg("384")
        .arg("--topk").arg("1")
        .assert()
        .success()
        .stdout(predicate::str::contains("vector:"));

    Ok(())
}

#[test]
fn test_keygen_creates_valid_keys() -> TestResult {
    let temp_dir = tempdir()?;
    let keys_path = temp_dir.path().join("keys");
    
    Command::cargo_bin("lllv")?
        .arg("keygen")
        .arg("--out")
        .arg(&keys_path)
        .assert()
        .success();
    
    // Verifica se os arquivos foram criados
    assert!(keys_path.join("public.key").exists());
    assert!(keys_path.join("secret.key").exists());
    
    // Verifica o formato das chaves
    let public_key = fs::read_to_string(keys_path.join("public.key"))?;
    let secret_key = fs::read_to_string(keys_path.join("secret.key"))?;
    
    assert!(public_key.starts_with("ed25519:"));
    assert!(secret_key.starts_with("ed25519:"));
    assert_eq!(public_key.len(), 72); // ed25519: + 64 hex chars
    assert_eq!(secret_key.len(), 72);
    
    Ok(())
}

#[test]
fn test_ingest_without_store() -> TestResult {
    let temp_dir = tempdir()?;
    let input_path = temp_dir.path().join("test.txt");
    let output_path = temp_dir.path().join("output.json");
    
    fs::write(&input_path, "Test content for vector embedding")?;
    
    Command::cargo_bin("lllv")?
        .arg("ingest")
        .arg("--input").arg(&input_path)
        .arg("--out").arg(&output_path)
        .arg("--no-store")
        .assert()
        .success()
        .stdout(predicate::str::contains("Escrito"));
    
    // Verifica que o arquivo JSON foi criado
    assert!(output_path.exists());
    
    // Verifica que é um JSON válido
    let json_content = fs::read_to_string(&output_path)?;
    let parsed: serde_json::Value = serde_json::from_str(&json_content)?;
    
    // Verifica campos essenciais
    assert!(parsed.get("vector_id").is_some());
    assert!(parsed.get("dim").is_some());
    assert!(parsed.get("vector").is_some());
    assert!(parsed.get("content_hash").is_some());
    
    Ok(())
}