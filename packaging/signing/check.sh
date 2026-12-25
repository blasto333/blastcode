#!/usr/bin/env bash
# List every missing signing setting by name. Never print a value.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=macos-env.sh
source "$here/macos-env.sh"

case "${1:-}" in
  mac)
    names='MACOS_CERTIFICATE_P12 MACOS_CERTIFICATE_PASSWORD APPLE_API_KEY_P8
      APPLE_API_KEY_ID APPLE_API_ISSUER_ID APPLE_TEAM_ID' ;;
  linux)
    names='LINUX_GPG_PRIVATE_KEY LINUX_GPG_PASSPHRASE LINUX_GPG_FINGERPRINT' ;;
  windows)
    names='AZURE_CLIENT_ID AZURE_TENANT_ID AZURE_SUBSCRIPTION_ID AZURE_SIGNING_ENDPOINT
      AZURE_SIGNING_ACCOUNT AZURE_CERTIFICATE_PROFILE AZURE_SIGNER_NAME' ;;
  *) echo 'Usage: check.sh mac|linux|windows' >&2; exit 2 ;;
esac

missing=''
for name in $names; do
  [[ "${!name:-}" =~ [^[:space:]] ]] || missing="$missing $name"
done
if [[ -n "$missing" ]]; then
  echo "::error::Signing is on, but these $1 settings are missing:$missing. See docs/CODE_SIGNING.md." >&2
  exit 1
fi
echo "Found every $1 signing setting."
