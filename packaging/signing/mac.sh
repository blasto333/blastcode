#!/usr/bin/env bash
# Sign and notarize one Mac compiler. Run on a disposable macOS runner.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
binary=${1:?Usage: mac.sh <compiler>}
# shellcheck source=macos-env.sh
source "$here/macos-env.sh"
bash "$here/check.sh" mac
[[ "$APPLE_TEAM_ID" =~ ^[A-Z0-9]{10}$ ]] || { echo '::error::Check APPLE_TEAM_ID.' >&2; exit 1; }

work=$(mktemp -d)
keychain="$work/signing.keychain-db"
cleanup() {
  security delete-keychain "$keychain" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT

password=$(openssl rand -hex 32)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 3600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
printf '%s' "$MACOS_CERTIFICATE_P12" | base64 --decode > "$work/certificate.p12"
security import "$work/certificate.p12" -k "$keychain" -P "$MACOS_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
# Without the partition list, codesign waits for a password dialog nobody can answer.
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" > /dev/null
security list-keychains -d user -s "$keychain" "$HOME/Library/Keychains/login.keychain-db"

identity=$(security find-identity -v -p codesigning "$keychain" |
  grep -F '"Developer ID Application: ' | grep -F "($APPLE_TEAM_ID)\"" | awk '{print $2}') || true
[[ "$identity" =~ ^[0-9A-F]{40}$ ]] || {
  echo '::error::Expected one valid Developer ID Application certificate for APPLE_TEAM_ID.' >&2
  exit 1
}

codesign --force --sign "$identity" --keychain "$keychain" --identifier dev.blasto.cli \
  --options runtime --timestamp "$binary"

# These certificate fields identify Apple's Developer ID authority and an Application certificate.
requirement="anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists"
requirement="$requirement and certificate leaf[field.1.2.840.113635.100.6.1.13] exists"
requirement="$requirement and certificate leaf[subject.OU] = \"$APPLE_TEAM_ID\""
codesign --verify --strict --verbose=2 -R="$requirement" "$binary"
details=$(codesign --display --verbose=2 "$binary" 2>&1)
grep -q '^Timestamp=' <<< "$details" || { echo '::error::The signature has no secure timestamp.' >&2; exit 1; }

printf '%s\n' "$APPLE_API_KEY_P8" > "$work/key.p8"
ditto -c -k "$binary" "$work/blasto.zip"
credentials=(--key "$work/key.p8" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID")
xcrun notarytool submit "$work/blasto.zip" "${credentials[@]}" \
  --wait --timeout 30m --output-format json > "$work/result.json" || {
  cat "$work/result.json" >&2
  echo '::error::Apple notarization did not finish.' >&2
  exit 1
}
if [[ "$(jq -r .status "$work/result.json")" != Accepted ]]; then
  xcrun notarytool log "$(jq -r .id "$work/result.json")" "${credentials[@]}" >&2 || true
  echo '::error::Apple rejected the compiler. Read the notarization log above.' >&2
  exit 1
fi

# A ticket cannot be stapled to a bare executable, so ask Apple for it online.
for attempt in 1 2 3 4 5; do
  if codesign --verify --strict --check-notarization -R='notarized' "$binary"; then
    echo 'Signed with Developer ID and notarized by Apple.'
    exit 0
  fi
  echo "Waiting for Apple to publish the ticket ($attempt of 5)."
  sleep 15
done
echo '::error::Apple accepted the compiler, but its ticket is not available yet.' >&2
exit 1
