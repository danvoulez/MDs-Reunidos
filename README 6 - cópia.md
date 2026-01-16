# Marketplace Lot Kit (Diamonds)

Gera um dataset **pronto para venda**: JSONL + metadata + assinatura HMAC + pacote (.car.zip) e estatísticas.

## Uso rápido (gera 10.000 spans sintéticos de exemplo)
```bash
cd marketplace_lot_kit
export LOGLINE_SECRET='troca-isto'

# 1) gerar dataset (10k)
./gen_dataset.py --out out/dataset.jsonl --n 10000 --tags base,pt,diamond

# 2) gerar metadata + assinar
./gen_metadata.py --jsonl out/dataset.jsonl --meta out/metadata.json

# 3) validar
./validate_dataset.py --jsonl out/dataset.jsonl --meta out/metadata.json

# 4) empacotar (CAR simplificado) e obter CID pseudo
./package_car.sh out/dataset.jsonl out/metadata.json
```

Arquivos produzidos:
- `out/dataset.jsonl` (spans com assinatura por registro)
- `out/metadata.json` (estatísticas + schema + termos)
- `out/preview.sample.jsonl` (100 exemplos)
- `dist/dataset.car.zip` (+ `dist/CID.txt`) — pronto para publicar ou ancorar em IPFS real depois
