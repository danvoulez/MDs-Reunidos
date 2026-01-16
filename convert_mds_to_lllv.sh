#!/bin/bash

# Script para converter todos os arquivos .md em vetores .lllv

LLLV_CLI="./lllv/target/release/lllv"
PUBKEY="./keys/public.key"
SECKEY="./keys/secret.key"
STORE="$HOME/.logline/lllv.sqlite"
WORKFLOW="mds-reunidos"
FLOW="initial-import"
DIM=384

# Contador
count=0
total=$(wc -l < md_files_list.txt)

echo "Processando $total arquivos .md..."

# Processar cada arquivo
while IFS= read -r file; do
    count=$((count + 1))

    # Verificar se o arquivo existe
    if [ ! -f "$file" ]; then
        echo "[$count/$total] SKIP: $file (não existe)"
        continue
    fi

    echo "[$count/$total] Processando: $file"

    # Ingerir o documento usando lllv CLI
    $LLLV_CLI ingest \
        --input "$file" \
        --pubkey "$PUBKEY" \
        --seckey "$SECKEY" \
        --workflow "$WORKFLOW" \
        --flow "$FLOW" \
        --dim $DIM \
        2>&1 | grep -v "^$" || echo "  ERRO ao processar $file"

    # Pequena pausa a cada 10 arquivos
    if [ $((count % 10)) -eq 0 ]; then
        echo "  --> Processados $count de $total arquivos..."
        sleep 0.5
    fi
done < md_files_list.txt

echo ""
echo "✅ Processamento concluído!"
echo "Total de arquivos processados: $count"
echo "Store SQLite: $STORE"
