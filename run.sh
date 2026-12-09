#!/usr/bin/env bash
# Roda o projeto sem decorar comando. Uso: ./run.sh [dev|cli|mcp|test|build|install|lint|help]
# Sem argumento: dev. Stack: rust + svelte (wry + tao).
set -euo pipefail
cd "$(dirname "$0")"

usage() {
  cat <<'EOF2'
uso: ./run.sh [comando] (padrão: dev)
  dev    compila as telas e abre o app
  cli    compila só o CLI e o servidor MCP, sem janela (target/release/salamandra e salamandra-mcp)
  mcp    roda o servidor MCP por stdio (para testar à mão)
  test   testes do CLI, do MCP e do núcleo (sem janela); use "test --workspace" para tudo
  build  build de release do app (no macOS gera target/release/Salamandra.app)
  install  gera o build e instala em ~/Applications (só macOS); fecha o app antes e abre depois
  lint   clippy no workspace inteiro
EOF2
}

front() { (cd app && npm ci --silent && npm run build); }

case "${1:-dev}" in
  dev) shift || true; front; cargo run -p salamandra-app -- "$@" ;;
  cli) shift || true; cargo build --release -p salamandra-cli -p salamandra-mcp "$@"
       echo "pronto: target/release/salamandra e target/release/salamandra-mcp" ;;
  mcp) shift || true; cargo run -q -p salamandra-mcp "$@" ;;
  test) shift || true; cargo test "$@" ;;
  build) shift || true; front; cargo build --release -p salamandra-app "$@"
         if [ "$(uname)" = Darwin ]; then packaging/macos/bundle.sh target/release/salamandra-app target/release; fi ;;
  install)
    [ "$(uname)" = Darwin ] || { echo "install só existe no macOS" >&2; exit 1; }
    shift || true; "$0" build "$@"
    dest="$HOME/Applications"; mkdir -p "$dest"
    # Fecha o app em execução (bandeja) para a cópia não falhar.
    pkill -x salamandra-app 2>/dev/null || true; sleep 1
    rm -rf "$dest/Salamandra.app"
    cp -R target/release/Salamandra.app "$dest/"
    echo "instalado em $dest/Salamandra.app"
    open "$dest/Salamandra.app" ;;
  lint) shift || true; cargo clippy --workspace --all-targets -- -D warnings "$@" ;;
  help|-h|--help) usage ;;
  *) usage >&2; exit 1 ;;
esac
