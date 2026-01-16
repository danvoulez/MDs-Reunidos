@≤12<1#!/bin/bash
set -e

echo "[LogLineOS Bootstrap] Iniciando bootstrap do nó..."

# 1. Detecta dispositivo
DEVICE_NAME=$(hostname)
echo "[1/7] Dispositivo detectado: $DEVICE_NAME"

# 2. Encontra .node.lll correspondente
NODE_FILE=$(find . -name "node::${DEVICE_NAME}.lll" | head -n 1)
if [ -z "$NODE_FILE" ]; then
  echo "[ERRO] Arquivo node::${DEVICE_NAME}.lll não encontrado. Abortando."
  exit 1
fi
echo "[2/7] Identidade computável carregada: $NODE_FILE"

# 3. Inicializa CLI do LogLineOS
if [ ! -f ./logline ]; then
  echo "[3/7] Baixando CLI do LogLineOS..."
  curl -L https://logline.world/downloads/logline-cli-latest -o logline
  chmod +x logline
else
  echo "[3/7] CLI já disponível."
fi

# 4. Registra nó na federação computável
echo "[4/7] Registrando nó na federação LogLine..."
./logline register --node "$NODE_FILE" --tailscale

# 5. Ativa spans, fallback e simulação
echo "[5/7] Ativando spans, fallback simbiótico e simulação local..."
./logline activate --features spans fallback simulate

# 6. Sobe daemon de orquestração
echo "[6/7] Iniciando daemon do LogLineOS..."
./logline daemon &

# 7. Confirma finalização
echo "[7/7] Bootstrap completo. Nó ativo e operando."
