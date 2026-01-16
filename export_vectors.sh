#!/bin/bash

# Script para exportar vetores do SQLite para arquivos .lllv individuais

LLLV_CLI="./lllv/target/release/lllv"
OUTPUT_DIR="./lllv_output"
WORKFLOW="mds-reunidos"

echo "Listando todos os vetores do workflow: $WORKFLOW"

# Listar todos os vetores (aumentando o limite para 1000)
$LLLV_CLI list --workflow "$WORKFLOW" --limit 1000 > vectors_list.txt

# Extrair os IDs dos vetores
vector_ids=$(grep "vector:" vectors_list.txt | awk '{print $1}' | sed 's/|//g' | sed 's/ //g')

count=0
total=$(echo "$vector_ids" | wc -l)

echo "Exportando $total vetores para $OUTPUT_DIR..."

# Criar diretório de saída se não existir
mkdir -p "$OUTPUT_DIR"

# Exportar cada vetor
for id in $vector_ids; do
    count=$((count + 1))

    # Nome do arquivo de saída (sanitizado)
    filename=$(echo "$id" | sed 's/vector://' | sed 's/[^a-zA-Z0-9]/_/g')
    output_file="$OUTPUT_DIR/${filename}.lllv.json"

    echo "[$count/$total] Exportando: $id -> $output_file"

    # Exportar vetor usando o comando show
    $LLLV_CLI show --id "$id" > "$output_file" 2>&1

    # Verificar se o arquivo foi criado corretamente
    if [ ! -s "$output_file" ]; then
        echo "  ERRO: Falha ao exportar $id"
        rm -f "$output_file"
    fi

    # Pequena pausa a cada 10 arquivos
    if [ $((count % 10)) -eq 0 ]; then
        echo "  --> Exportados $count de $total vetores..."
        sleep 0.2
    fi
done

echo ""
echo "✅ Exportação concluída!"
echo "Total de vetores exportados: $count"
echo "Diretório de saída: $OUTPUT_DIR"
echo ""
echo "Verificando arquivos criados:"
ls -lh "$OUTPUT_DIR" | head -10
