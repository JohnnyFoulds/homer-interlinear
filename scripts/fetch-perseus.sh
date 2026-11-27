#!/usr/bin/env bash
# Fetch the open Perseus data used by the Homer interlinear into data/perseus/ (git-ignored).
# All of it is published by the Perseus Digital Library under CC BY-SA; see README.md for attribution.
set -euo pipefail

DEST="${1:-$(cd "$(dirname "$0")/.." && pwd)/data/perseus}"
mkdir -p "$DEST"

sparse_clone() { # url dir paths...
  local url=$1 dir=$2; shift 2
  if [ -d "$DEST/$dir/.git" ]; then
    git -C "$DEST/$dir" pull --ff-only
  else
    git clone --depth 1 --filter=blob:none --sparse "$url" "$DEST/$dir"
    git -C "$DEST/$dir" sparse-checkout set --no-cone "$@"
  fi
}

# Homer Greek text: Iliad (Monro-Allen) and Odyssey (Murray), TEI, CTS urn:cts:greekLit:tlg0012
sparse_clone https://github.com/PerseusDL/canonical-greekLit.git canonical-greekLit '/data/tlg0012/'
# Ancient Greek Dependency Treebank v2.1 for both poems
sparse_clone https://github.com/PerseusDL/treebank_data.git treebank_data \
  '/v2.1/Greek/texts/tlg0012*' '/README*' '/v2.1/Greek/README*' '/LICENSE*'
# Liddell-Scott-Jones (LSJ), TEI
sparse_clone https://github.com/PerseusDL/lexica.git lexica '/CTS_XML_TEI/perseus/pdllex/grc/lsj/'

# Autenrieth, A Homeric Dictionary (Perseus:text:1999.04.0073), TEI from the Perseus 4.0 download service
if [ ! -s "$DEST/autenrieth.xml" ]; then
  curl -fsSL 'https://www.perseus.tufts.edu/hopper/dltext?doc=Perseus%3Atext%3A1999.04.0073' -o "$DEST/autenrieth.xml" \
    || echo "warning: Autenrieth download failed; fetch Perseus:text:1999.04.0073 manually into $DEST/autenrieth.xml" >&2
fi

echo "Perseus data in $DEST"
