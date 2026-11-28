#!/usr/bin/env bash
# Yakamoz promises to never collect data. This guard fails the build if any networking,
# HTTP, TLS or telemetry crate sneaks into the dependency tree on any supported platform.
set -euo pipefail

FORBIDDEN='^(reqwest|hyper|hyper-util|ureq|curl|curl-sys|isahc|surf|attohttpc|http|h2|tokio|rustls|native-tls|openssl|openssl-sys|sentry|sentry-core|opentelemetry|posthog-rs|segment|tungstenite|websocket|socket2|mio)$'

status=0
for target in aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  # On its own line so a failing `cargo tree` (stale lockfile, resolver error) stops the
  # script instead of being mistaken for "no matches".
  tree=$(cargo tree --locked --target "$target" -e normal --prefix none)
  found=$(printf '%s\n' "$tree" | awk '{print $1}' | sort -u | grep -E "$FORBIDDEN" || true)
  if [[ -n "$found" ]]; then
    echo "::error::network-capable crates found for $target:"
    echo "$found"
    status=1
  else
    echo "ok: no network crates for $target"
  fi
done
exit $status
