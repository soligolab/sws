#!/usr/bin/env bash
# Builds the LLExec plugin LLXPlugin_SwsBridge.so for arm64 (PLX800, WP630, TC620).
# Plan docs/plans/2026-11-23-logiclab-memoria-diretta.md. The compiler is the one
# of the aarch64 builder image (Ubuntu 24.04, glibc 2.39): the plugin must not ask
# a glibc newer than the one of the device (PixsysOS 2.2.0: 2.39).
#
# Usage: scripts/build_llx_plugin.sh      -> dist/llexec-plugin/arm64/LLXPlugin_SwsBridge.so
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$REPO/dist/llexec-plugin/arm64"
mkdir -p "$OUT"
podman run --rm -v "$REPO/llexec-plugin:/src:ro,Z" -v "$OUT:/out:Z" localhost/sws-runtime-builder:aarch64-cross \
  aarch64-linux-gnu-gcc -std=gnu11 -O2 -Wall -Wextra -Werror -fPIC -shared -fvisibility=hidden \
  -o /out/LLXPlugin_SwsBridge.so /src/sws_llx.c -lpthread
"$REPO/scripts/check_llx_plugin.sh" "$OUT/LLXPlugin_SwsBridge.so"
