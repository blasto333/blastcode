#!/usr/bin/env bash
# Test signing offline with a throwaway key. Needs no real credentials.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work=$(mktemp -d)
cleanup() {
  gpgconf --homedir "$work/keys" --kill all 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT
fail() { echo "FAIL $1" >&2; exit 1; }

fixture() {
  mkdir "$work/$1"
  printf 'sample archive\n' > "$work/$1/blasto-1.2.3-linux-x64.tar.gz"
  printf 'sample binary\n' > "$work/$1/blasto-1.2.3-linux-x64"
  printf 'sample installer\n' > "$work/$1/Blasto-1.2.3-x64.msi"
  (cd "$work/$1" && sha256sum -- *.tar.gz blasto-1.2.3-linux-x64 *.msi > SHA256SUMS)
}

# Refuse the run, name the problem and leave no signatures behind.
rejects() {
  local folder=$1 expected=$2 output
  shift 2
  if output=$(env "$@" bash "$here/linux.sh" "$work/$folder" 2>&1); then fail "accepted $expected"; fi
  [[ "$output" == *"$expected"* ]] || fail "expected $expected in: $output"
  [[ -z "$(find "$work/$folder" -name '*.asc')" ]] || fail "left a signature after $expected"
}

mkdir -m 700 "$work/keys"
key() { gpg --homedir "$work/keys" --batch --pinentry-mode loopback --passphrase test-only "$@"; }
key --quick-generate-key 'Blasto signing test <test@example.invalid>' ed25519 cert 1d
fingerprint=$(key --with-colons --list-keys | awk -F: '$1 == "fpr" && !seen++ {print $10}')
key --quick-add-key "$fingerprint" ed25519 sign 1d
export LINUX_GPG_PRIVATE_KEY LINUX_GPG_PASSPHRASE LINUX_GPG_FINGERPRINT
LINUX_GPG_PRIVATE_KEY=$(key --armor --export-secret-subkeys "$fingerprint")
LINUX_GPG_PASSPHRASE=test-only
LINUX_GPG_FINGERPRINT=$fingerprint

fixture signed
bash "$here/linux.sh" "$work/signed"
for file in blasto-1.2.3-linux-x64.tar.gz blasto-1.2.3-linux-x64 SHA256SUMS; do
  key --verify "$work/signed/$file.asc" "$work/signed/$file" || fail "could not verify $file"
done
[[ -f "$work/signed/blasto-release-key.asc" ]] || fail 'missing blasto-release-key.asc'
gpg --homedir "$work/keys" --batch --quiet --import "$work/signed/blasto-release-key.asc"
printf 'changed\n' >> "$work/signed/SHA256SUMS"
if key --verify "$work/signed/SHA256SUMS.asc" "$work/signed/SHA256SUMS"; then fail 'accepted changed checksums'; fi

fixture rejected
for name in LINUX_GPG_PRIVATE_KEY LINUX_GPG_PASSPHRASE LINUX_GPG_FINGERPRINT; do
  rejects rejected "$name" "$name="
done
rejects rejected 'does not match LINUX_GPG_FINGERPRINT' LINUX_GPG_FINGERPRINT=0000000000000000000000000000000000000000
rejects rejected 'full 40-character fingerprint' "LINUX_GPG_FINGERPRINT=${fingerprint:24}"
printf 'changed\n' >> "$work/rejected/Blasto-1.2.3-x64.msi"
rejects rejected 'Blasto-1.2.3-x64.msi: FAILED'

for platform in mac windows; do
  if output=$(env -i PATH="$PATH" bash "$here/check.sh" "$platform" 2>&1); then fail "accepted empty $platform settings"; fi
  [[ "$output" == *"these $platform settings are missing"* ]] || fail "unexpected $platform message"
done
if output=$(env -i PATH="$PATH" MACOS_CERTIFICATE_P12=private-fixture bash "$here/check.sh" mac 2>&1); then
  fail 'accepted partial mac settings'
fi
[[ "$output" == *APPLE_TEAM_ID* && "$output" != *MACOS_CERTIFICATE_P12* && "$output" != *private-fixture* ]] ||
  fail 'printed a saved setting'

# Older Apple certificate names must not satisfy the Mac check.
if output=$(env -i PATH="$PATH" \
  APPLE_CERTIFICATE_P12=legacy-p12 APPLE_CERTIFICATE_PASSWORD=legacy-password \
  APPLE_API_KEY_P8=legacy-p8 APPLE_API_KEY_ID=ABCDE12345 \
  APPLE_API_ISSUER_ID=issuer APPLE_TEAM_ID=TEAMID1234 \
  bash "$here/check.sh" mac 2>&1); then
  fail 'accepted legacy Mac certificate names'
fi
[[ "$output" == *MACOS_CERTIFICATE_P12* && "$output" == *MACOS_CERTIFICATE_PASSWORD* ]] ||
  fail "legacy Mac names did not name the current secrets: $output"

if ! output=$(env -i PATH="$PATH" \
  MACOS_CERTIFICATE_P12=mac-p12 MACOS_CERTIFICATE_PASSWORD=mac-password \
  APPLE_API_KEY_P8=mac-p8 APPLE_API_KEY_ID=ABCDE12345 \
  APPLE_API_ISSUER_ID=issuer APPLE_TEAM_ID=TEAMID1234 \
  bash "$here/check.sh" mac 2>&1); then
  fail "rejected complete Mac settings: $output"
fi
[[ "$output" == *'Found every mac signing setting.'* ]] || fail 'complete Mac settings did not pass'

# AZURE_SIGNER_NAME is optional. The six Azure variables are required.
if ! output=$(env -i PATH="$PATH" \
  AZURE_CLIENT_ID=client AZURE_TENANT_ID=tenant AZURE_SUBSCRIPTION_ID=subscription \
  AZURE_SIGNING_ENDPOINT=https://eus.codesigning.azure.net \
  AZURE_SIGNING_ACCOUNT=account AZURE_CERTIFICATE_PROFILE=profile \
  bash "$here/check.sh" windows 2>&1); then
  fail "rejected Windows settings without AZURE_SIGNER_NAME: $output"
fi
[[ "$output" == *'Found every windows signing setting.'* ]] || fail 'optional Windows publisher did not pass'
echo 'Signing checks passed.'
