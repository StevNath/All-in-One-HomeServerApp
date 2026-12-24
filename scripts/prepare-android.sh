#!/usr/bin/env bash
# Post-`tauri android init` patch: allow cleartext HTTP to LAN/Tailscale hosts in release
# builds and request local-network access on Android 17+. Idempotent; run from repo root.
set -euo pipefail

MANIFEST="src-tauri/gen/android/app/src/main/AndroidManifest.xml"
if [ ! -f "$MANIFEST" ]; then
  echo "Missing $MANIFEST — run 'npm run tauri android init' first." >&2
  exit 1
fi

# Cleartext: release template sets usesCleartextTraffic=false; WebView refuses http:// LAN URLs.
if grep -q 'android:usesCleartextTraffic' "$MANIFEST"; then
  sed -i 's/android:usesCleartextTraffic="[^"]*"/android:usesCleartextTraffic="true"/' "$MANIFEST"
else
  sed -i 's/<application /<application android:usesCleartextTraffic="true" /' "$MANIFEST"
fi

# Local network (Android 17+): required for LAN/Tailscale access on release devices.
if ! grep -q 'android.permission.ACCESS_LOCAL_NETWORK' "$MANIFEST"; then
  sed -i 's|<application|<uses-permission android:name="android.permission.ACCESS_LOCAL_NETWORK" />\n    <application|' "$MANIFEST"
fi

echo "Patched $MANIFEST"
