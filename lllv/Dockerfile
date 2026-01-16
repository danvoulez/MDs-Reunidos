# ---- Builder Stage ----
# Usa a imagem oficial do Rust
FROM rust:1.79 as builder

# Cria um diretório de trabalho
WORKDIR /usr/src/lllv

# Copia os arquivos do projeto
COPY . .

# Instala dependências de build (como sqlite)
RUN apt-get update && apt-get install -y libsqlite3-dev

# Constrói a API em modo release
RUN cargo build --release -p lllv_api

# ---- Final Stage ----
# Usa uma imagem base leve
FROM debian:bookworm-slim

# Instala dependências de runtime (como sqlite)
RUN apt-get update && apt-get install -y libsqlite3-0

# Copia o binário compilado do builder
COPY --from=builder /usr/src/lllv/target/release/lllv_api /usr/local/bin/lllv_api

# Expõe a porta padrão da API
EXPOSE 8787

# Define o comando padrão para rodar a API
# O store será montado como um volume em /data
CMD ["lllv_api", "--store", "/data/lllv.sqlite", "--addr", "0.0.0.0:8787"]