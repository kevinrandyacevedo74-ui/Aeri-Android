#!/usr/bin/env bash
# Linux, Android SDK platform 35, Build Tools 35 and NDK r27d. No Gradle project required.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
out=$root/target/android
ndk=${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME}
tools=${BUILD_TOOLS:-${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/35.0.0}
platform=${ANDROID_JAR:-$ANDROID_HOME/platforms/android-35/android.jar}
bin=$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin
export ANDROID_NDK_ROOT=$ndk PATH=$bin:$tools:$PATH
variant=${1:-mobile}
case "$variant" in
    mobile) apk=$out/Aeri-arm64-debug.apk ;;
    tv) apk=$out/Aeri-TV-debug.apk ;;
    *) echo "Usage: $0 [mobile|tv]" >&2; exit 2 ;;
esac
mkdir -p "$out"
work=$(mktemp -d "${TMPDIR:-$out}/build.XXXXXX")
rustc --edition=2024 android/variant.rs -o "$work/variant"
"$work/variant" "$variant" "$work" build
cd "$work"
mkdir -p res/drawable classes
cp "$root/assets/icon/icon.png" res/drawable/
cp -r "$root/android/res/." res/
python3 "$root/android/launcher_icons.py" res/drawable
aapt2 compile --dir res -o resources.zip
aapt2 link -I "$platform" --manifest AndroidManifest.xml --java generated -o base.apk resources.zip
sources=(Distribution.java "$root"/android/java/app/aerimusic/android/*.java generated/app/aerimusic/android/R.java)
if [[ -n "${ECJ_JAR:-}" ]]; then
    java -jar "$ECJ_JAR" -proc:none -1.8 -bootclasspath "$platform:$tools/core-lambda-stubs.jar" -d classes "${sources[@]}"
else
    javac -source 8 -target 8 -bootclasspath "$platform:$tools/core-lambda-stubs.jar" -d classes "${sources[@]}"
fi
d8 --min-api 28 --lib "$platform" --output . classes/app/aerimusic/android/*.class
zip -q base.apk classes.dex lib/*/*.so
zipalign -f -P 16 4 base.apk aligned.apk
key=$out/debug.keystore
if [[ ! -e "$key" ]]; then
    keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey \
        -keyalg RSA -keysize 2048 -validity 3650 -dname "CN=Android Debug,O=Android,C=US"
fi
apksigner sign --ks "$key" --ks-pass pass:android --out "$apk" aligned.apk
apksigner verify --verbose "$apk"
zipalign -c -P 16 4 "$apk"
echo "$apk"
