#!/usr/bin/env bash
# Verify a signed Mac artifact. Bare CLI binaries use an online notarization check.
# Bundles, disk images and packages are stapled and assessed with Gatekeeper.
set -euo pipefail

path=${1:?Usage: verify-mac.sh <path>}
[[ -e "$path" ]] || { echo "::error::Missing Mac artifact: $path" >&2; exit 1; }

codesign --verify --deep --strict --verbose=2 "$path"

case "$path" in
  *.app|*.dmg|*.pkg)
    xcrun stapler staple "$path"
    xcrun stapler validate "$path"
    spctl --assess --verbose=2 "$path"
    echo "Verified stapled notarization for $path."
    ;;
  *)
    # A ticket cannot be stapled to a bare executable, so ask Apple for it online.
    for attempt in 1 2 3 4 5; do
      if codesign --verify --deep --strict --check-notarization -R='notarized' "$path"; then
        echo 'Signed with Developer ID and notarized by Apple.'
        exit 0
      fi
      echo "Waiting for Apple to publish the ticket ($attempt of 5)."
      sleep 15
    done
    echo '::error::Apple accepted the compiler, but its ticket is not available yet.' >&2
    exit 1
    ;;
esac
