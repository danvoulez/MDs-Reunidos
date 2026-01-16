# UBL Edge — WASM Policy Engine + Worker (permanente)

## Build do WASM (no LAB 256 ou local)
```bash
cd policy-engine-wasm
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
mkdir -p ../worker/build
cp target/wasm32-unknown-unknown/release/policy_engine_wasm.wasm ../worker/build/policy_engine.wasm
```

## Worker (Cloudflare)
1. Edite `worker/wrangler.toml`:
   - `ACCESS_AUD`, `ACCESS_JWKS` (da app do Cloudflare Access)
   - `POLICY_PUBKEY_B64` (mesma pública do proxy, em **base64 do PEM**)
   - `kv_namespaces.id` para o teu `UBL_FLAGS`
2. Grave na KV:
   ```bash
   wrangler kv:key put --binding=UBL_FLAGS --key=policy_pack --path=/etc/ubl/nova/policy/pack.json
   wrangler kv:key put --binding=UBL_FLAGS --key=policy_yaml --path=/etc/ubl/nova/policy/ubl_core_v1.yaml
   ```
3. Faça deploy:
   ```bash
   cd worker
   wrangler deploy
   ```

## Observação de segurança
- No edge, verificamos **assinatura do pack** (Ed25519). A checagem de BLAKE3 do YAML é **enforçada no proxy Rust**, garantindo coerência extremo‑a‑extremo.
