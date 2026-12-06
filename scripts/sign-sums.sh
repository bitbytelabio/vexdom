#!/usr/bin/env bash
# Signs <dir>/SHA256SUMS into <dir>/SHA256SUMS.minisig with the release key (ADR-031), then checks
# the signature against crates/vexdom-update/assets/minisign.pub, the key `vexdom update` and
# Vexdom.app verify with. MINISIGN_SECRET_KEY is the passwordless (minisign -G -W) secret key
# file's content. Runs on Linux x86_64 CI runners (release.yml, firefox-addon.yml).
set -euo pipefail

dir=${1:?usage: scripts/sign-sums.sh <dir>}
if [ -z "${MINISIGN_SECRET_KEY:-}" ]; then
  echo "::error::secret MINISIGN_SECRET_KEY is empty; store the minisign secret key (generated with minisign -G -W) as that secret"
  exit 1
fi
tmp=${RUNNER_TEMP:-${TMPDIR:-/tmp}}
curl -fsSL -o "$tmp/minisign.tar.gz" \
  https://github.com/jedisct1/minisign/releases/download/0.12/minisign-0.12-linux.tar.gz
tar xzf "$tmp/minisign.tar.gz" -C "$tmp"
minisign="$tmp/minisign-linux/x86_64/minisign"
umask 077
key=$(mktemp "$tmp/minisign-key.XXXXXX")
trap 'rm -f "$key"' EXIT
printf '%s\n' "$MINISIGN_SECRET_KEY" > "$key"
# The key has no password (-W), so minisign reads nothing from stdin.
"$minisign" -S -s "$key" -m "$dir/SHA256SUMS" -x "$dir/SHA256SUMS.minisig" </dev/null
"$minisign" -V -p "$(dirname "$0")/../crates/vexdom-update/assets/minisign.pub" -m "$dir/SHA256SUMS" -x "$dir/SHA256SUMS.minisig"
