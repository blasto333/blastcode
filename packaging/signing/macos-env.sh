#!/usr/bin/env bash
# Prefer the standard Mac secret names. Accept the older Apple names during migration.
# Source this file. Do not run it.

if [[ ! "${MACOS_CERTIFICATE_P12:-}" =~ [^[:space:]] && "${APPLE_CERTIFICATE_P12:-}" =~ [^[:space:]] ]]; then
  MACOS_CERTIFICATE_P12=$APPLE_CERTIFICATE_P12
fi
if [[ ! "${MACOS_CERTIFICATE_PASSWORD:-}" =~ [^[:space:]] && "${APPLE_CERTIFICATE_PASSWORD:-}" =~ [^[:space:]] ]]; then
  MACOS_CERTIFICATE_PASSWORD=$APPLE_CERTIFICATE_PASSWORD
fi
