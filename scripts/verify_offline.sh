#!/usr/bin/env bash
# Fails if the offline release APK/manifest requests INTERNET or pulls network SDKs.
set -euo pipefail
cd "$(dirname "$0")/.."
APK="${1:-android/app/build/outputs/apk/offline/release/app-offline-release.apk}"
[ -f "$APK" ] || { echo "APK not found: $APK"; exit 2; }
AAPT="$(ls "${ANDROID_HOME:-$ANDROID_SDK_ROOT}"/build-tools/*/aapt2 | tail -1)"
if "$AAPT" dump permissions "$APK" | grep -q "android.permission.INTERNET"; then
  echo "FAIL: INTERNET permission present"; exit 1
fi
if (cd android && ./gradlew -q :app:dependencies --configuration offlineReleaseRuntimeClasspath | grep -Ei "okhttp|retrofit|firebase|crashlytics|analytics|ktor-client"); then
  echo "FAIL: network/analytics dependency found"; exit 1
fi
echo "PASS: no INTERNET permission, no network SDKs"
