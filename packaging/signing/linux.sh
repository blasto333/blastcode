#!/usr/bin/env bash
# Sign the Linux archive and the final checksum list. Add every other download first.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
downloads=${1:?Usage: linux.sh <downloads>}
bash "$here/check.sh" linux
cd "$downloads"

fingerprint=$(printf '%s' "$LINUX_GPG_FINGERPRINT" | tr -d '[:space:]' | tr a-f A-F)
[[ "$fingerprint" =~ ^[0-9A-F]{40}$ ]] || {
  echo '::error::LINUX_GPG_FINGERPRINT must be the full 40-character fingerprint.' >&2
  exit 1
}
shopt -s nullglob
archives=(blasto-*-linux-x64.tar.gz)
[[ ${#archives[@]} == 1 ]] || { echo '::error::Expected one Linux archive.' >&2; exit 1; }
archive=${archives[0]}
grep -qF "  $archive" SHA256SUMS || { echo '::error::SHA256SUMS does not list the Linux archive.' >&2; exit 1; }
sha256sum -c SHA256SUMS

work=$(mktemp -d)
cleanup() {
  gpgconf --homedir "$work/private" --kill all 2>/dev/null || true
  gpgconf --homedir "$work/public" --kill all 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT
mkdir -m 700 "$work/private" "$work/public"

printf '%s\n' "$LINUX_GPG_PRIVATE_KEY" | gpg --homedir "$work/private" --batch --quiet --import
gpg --homedir "$work/private" --batch --list-secret-keys "$fingerprint" > /dev/null || {
  echo '::error::The private key does not match LINUX_GPG_FINGERPRINT.' >&2
  exit 1
}
for file in "$archive" SHA256SUMS; do
  gpg --homedir "$work/private" --batch --pinentry-mode loopback --passphrase-fd 0 \
    --local-user "$fingerprint" --digest-algo SHA512 --armor --detach-sign \
    --output "$file.asc" "$file" <<< "$LINUX_GPG_PASSPHRASE"
done
gpg --homedir "$work/private" --batch --armor --export "$fingerprint" > blasto-release-key.asc

# Check the result as a user would, with only the public key.
gpg --homedir "$work/public" --batch --quiet --import blasto-release-key.asc
for file in "$archive" SHA256SUMS; do
  status=$(gpg --homedir "$work/public" --batch --status-fd 1 --verify "$file.asc" "$file") || {
    echo "::error::The signature for $file is not valid." >&2
    exit 1
  }
  # The last VALIDSIG field is the primary key, even when a subkey signs.
  signer=$(awk '$2 == "VALIDSIG" {print $NF}' <<< "$status")
  [[ "$signer" == "$fingerprint" ]] || { echo "::error::Unexpected signer for $file." >&2; exit 1; }
done
echo "Signed $archive and SHA256SUMS with $fingerprint."
