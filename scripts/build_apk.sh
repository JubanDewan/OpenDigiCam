#!/usr/bin/env bash
set -euo pipefail

# Skrip otomatisasi build OpenDigiCam (Rust Core + UniFFI Kotlin + Android APK) untuk Linux/macOS.
# Contoh:
#   ./scripts/build_apk.sh --check-env
#   ./scripts/build_apk.sh --mode debug
#   ./scripts/build_apk.sh --mode release --install

MODE="debug"
ABIS=("arm64-v8a" "armeabi-v7a")
SKIP_RUST=0
INSTALL=0
CHECK_ENV=0
MIN_SDK=26

while [[ $# -gt 0 ]]; do
  case "$1" in
    --mode)
      MODE="$2"
      shift 2
      ;;
    --abis)
      IFS=',' read -r -a ABIS <<< "$2"
      shift 2
      ;;
    --skip-rust)
      SKIP_RUST=1
      shift
      ;;
    --install)
      INSTALL=1
      shift
      ;;
    --check-env)
      CHECK_ENV=1
      shift
      ;;
    *)
      echo "Argumen tidak dikenal: $1" >&2
      exit 1
      ;;
  esac
done

if [[ "$MODE" != "debug" && "$MODE" != "release" ]]; then
  echo "Mode harus 'debug' atau 'release', diterima: $MODE" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
RUST_DIR="$PROJECT_ROOT/rust-core"
ANDROID_DIR="$PROJECT_ROOT/android-app"
JNILIBS_DIR="$ANDROID_DIR/app/src/main/jniLibs"
KOTLIN_OUT="$ANDROID_DIR/app/src/main/java"

export PATH="$HOME/.cargo/bin:$PATH"

if [[ -z "${ANDROID_HOME:-}" ]]; then
  for candidate in "${ANDROID_SDK_ROOT:-}" "$HOME/Android/Sdk" "$HOME/Library/Android/sdk"; do
    if [[ -n "$candidate" && -d "$candidate" ]]; then
      export ANDROID_HOME="$candidate"
      export ANDROID_SDK_ROOT="$candidate"
      break
    fi
  done
fi

if [[ -z "${ANDROID_NDK_HOME:-}" && -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME/ndk" ]]; then
  LATEST_NDK="$(ls -1 "$ANDROID_HOME/ndk" | sort -V | tail -n 1 || true)"
  if [[ -n "$LATEST_NDK" ]]; then
    export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/$LATEST_NDK"
  fi
fi

echo "==> Memeriksa Environment Build OpenDigiCam"
echo "JAVA_HOME        : ${JAVA_HOME:-<belum diatur>}"
echo "ANDROID_HOME     : ${ANDROID_HOME:-<belum diatur>}"
echo "ANDROID_NDK_HOME : ${ANDROID_NDK_HOME:-<belum diatur>}"

MISSING=()
command -v java >/dev/null 2>&1 || MISSING+=("JDK 17/21")
[[ -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME" ]] || MISSING+=("Android SDK (ANDROID_HOME)")

if [[ "$SKIP_RUST" -eq 0 ]]; then
  command -v rustup >/dev/null 2>&1 || MISSING+=("rustup")
  command -v cargo >/dev/null 2>&1 || MISSING+=("cargo")
  command -v cargo-ndk >/dev/null 2>&1 || MISSING+=("cargo-ndk (cargo install cargo-ndk)")
  [[ -n "${ANDROID_NDK_HOME:-}" && -d "$ANDROID_NDK_HOME" ]] || MISSING+=("Android NDK r27+")
  if command -v rustup >/dev/null 2>&1; then
    TARGETS="$(rustup target list --installed)"
    for abi in "${ABIS[@]}"; do
      case "$abi" in
        arm64-v8a)   triple="aarch64-linux-android" ;;
        armeabi-v7a) triple="armv7-linux-androideabi" ;;
        x86_64)      triple="x86_64-linux-android" ;;
        *)           triple="" ;;
      esac
      if [[ -n "$triple" && "$TARGETS" != *"$triple"* ]]; then
        MISSING+=("rustup target $triple (rustup target add $triple)")
      fi
    done
  fi
fi

if [[ "${#MISSING[@]}" -gt 0 ]]; then
  echo "Prasyarat yang belum terpenuhi:" >&2
  for item in "${MISSING[@]}"; do
    echo "  - $item" >&2
  done
  exit 1
fi

echo "Semua prasyarat environment terpenuhi."
if [[ "$CHECK_ENV" -eq 1 ]]; then
  exit 0
fi

if [[ "$SKIP_RUST" -eq 0 ]]; then
  echo "==> Mengompilasi Rust Core untuk ABI: ${ABIS[*]}"
  mkdir -p "$JNILIBS_DIR"
  NDK_ARGS=(ndk --platform "$MIN_SDK")
  for abi in "${ABIS[@]}"; do
    NDK_ARGS+=(-t "$abi")
  done
  NDK_ARGS+=(-o "$JNILIBS_DIR" build -p opendigicam-ffi)
  if [[ "$MODE" == "release" ]]; then
    NDK_ARGS+=(--release)
  fi

  (cd "$RUST_DIR" && cargo "${NDK_ARGS[@]}")

  echo "==> Menghasilkan Kotlin UniFFI bindings"
  PROFILE_DIR="$MODE"
  LIB_PATH=""
  for candidate in \
    "$RUST_DIR/target/aarch64-linux-android/$PROFILE_DIR/libopendigicam_core.so" \
    "$RUST_DIR/target/armv7-linux-androideabi/$PROFILE_DIR/libopendigicam_core.so" \
    "$JNILIBS_DIR/arm64-v8a/libopendigicam_core.so" \
    "$JNILIBS_DIR/armeabi-v7a/libopendigicam_core.so"; do
    if [[ -f "$candidate" ]]; then
      LIB_PATH="$candidate"
      break
    fi
  done

  if [[ -z "$LIB_PATH" ]]; then
    echo "libopendigicam_core.so tidak ditemukan untuk uniffi-bindgen." >&2
    exit 1
  fi

  (cd "$RUST_DIR" && cargo run -p uniffi-bindgen -- generate \
    --library "$LIB_PATH" \
    --language kotlin \
    --out-dir "$KOTLIN_OUT")
fi

echo "==> Membangun APK Android ($MODE)"
GRADLE_TASK="assembleDebug"
[[ "$MODE" == "release" ]] && GRADLE_TASK="assembleRelease"
(cd "$ANDROID_DIR" && ./gradlew "$GRADLE_TASK")

APK_PATH="$(find "$ANDROID_DIR/app/build/outputs/apk/$MODE" -name '*.apk' -type f | head -n 1)"
if [[ -z "$APK_PATH" ]]; then
  echo "File APK tidak ditemukan." >&2
  exit 1
fi

echo "==> Build APK Berhasil!"
echo "APK: $APK_PATH"

if [[ "$INSTALL" -eq 1 ]]; then
  echo "==> Memasang APK via adb"
  adb install -r "$APK_PATH"
fi
