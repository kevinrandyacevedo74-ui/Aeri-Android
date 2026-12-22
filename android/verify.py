"""Static APK and native ABI checks, plus Aeri's host-side layout tests."""
import os
from pathlib import Path
import re
import subprocess as sp
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

repo = Path(__file__).resolve().parent.parent
apk = Path(sys.argv[1]) if len(sys.argv) > 1 else repo / "target/android/Aeri-arm64-debug.apk"
tools = Path(os.environ.get("BUILD_TOOLS") or Path(os.environ["ANDROID_HOME"]) / "build-tools/35.0.0")
llvm = Path(os.environ["ANDROID_NDK_HOME"]) / "toolchains/llvm/prebuilt/linux-x86_64"
system = llvm / "sysroot/usr/lib/aarch64-linux-android/28"


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def symbols(elf):
    lines = sp.check_output([llvm / "bin/llvm-nm", "-D", elf], text=True).splitlines()
    return [(p[-2], p[-1].split("@")[0]) for line in lines if len(p := line.split()) >= 2]


def exports(elf):
    return {name for kind, name in symbols(elf) if kind not in ("U", "w", "v")}


def check_elf(elf):
    info = sp.check_output([llvm / "bin/llvm-readelf", "-hlWd", elf], text=True)
    require("AArch64" in info, f"Unexpected architecture in {elf}")
    loads = [line.split() for line in info.splitlines() if line.strip().startswith("LOAD ")]
    require(loads and all(int(row[-1], 16) >= 16384 for row in loads), f"Unaligned {elf}")
    available = set()
    for name in re.findall(r"Shared library: \[(.*?)\]", info):
        lib = elf.parent / name
        available.update(exports(lib if lib.exists() else system / name))
    missing = {name for kind, name in symbols(elf) if kind == "U"} - available
    require(not missing, f"{elf.name}: unresolved on API 28: {sorted(missing)}")
    print(elf.name, "ARM64, 16 KiB segments, required imports found on API 28")


sp.run([tools / "apksigner", "verify", "--verbose", apk], check=True)
sp.run([tools / "zipalign", "-c", "-P", "16", "4", apk], check=True)
manifest = sp.check_output([tools / "aapt", "dump", "badging", apk], text=True)
for entry in ("package: name='app.aerimusic.android' versionCode='5' versionName='0.5.0-android.5'", "sdkVersion:'28'", "targetSdkVersion:'35'", "native-code: 'arm64-v8a'",
              "launchable-activity: name='app.aerimusic.android.AeriActivity'",
              "uses-permission: name='android.permission.INTERNET'"):
    require(entry in manifest, "Missing manifest entry " + entry)

if len(sys.argv) > 2:
    previous = Path(sys.argv[2])
    old_manifest = sp.check_output([tools / "aapt", "dump", "badging", previous], text=True)
    require("package: name='app.aerimusic.android' versionCode='4'" in old_manifest, "Expected Android build 4")

    def certificate(path):
        info = sp.check_output([tools / "apksigner", "verify", "--print-certs", path], text=True)
        return re.findall(r"Signer #\d+ certificate SHA-256 digest: ([0-9a-f]{64})", info)

    current = certificate(apk)
    require(len(current) == 1 and current == certificate(previous), "APK certificate mismatch")
    print("app.aerimusic.android · versionCode 4 → 5 · same certificate SHA-256", current[0], flush=True)

with TemporaryDirectory() as tmp:
    with ZipFile(apk) as package:
        require(package.testzip() is None, "Corrupt APK")
        dex = Path(package.extract("classes.dex", tmp))
        for name in ("libc++_shared.so", "libaeri.so"):
            check_elf(Path(package.extract("lib/arm64-v8a/" + name, tmp)))
    native = exports(Path(tmp) / "lib/arm64-v8a/libaeri.so")
    methods = {"ANativeActivity_onCreate", "android_main"}
    methods.update("Java_app_aerimusic_android_AeriActivity_" + name for name in ("command", "edit", "label", "insets"))
    require(not methods - native, f"Missing JNI exports: {methods - native}")
    classes = sp.check_output([tools / "dexdump", dex], text=True)
    for name in ("AeriActivity", "Playback", "Vault", "Keyboard", "Documents", "Avc", "Edges", "SafeArea", "ArtworkSlot", "SessionState"):
        require("Lapp/aerimusic/android/" + name + ";" in classes, "Missing class " + name)
    signatures = {
        "command": "(Ljava/lang/String;J)V",
        "onSkipToPrevious": "()V",
        "onSkipToNext": "()V",
        "onRewind": "()V",
        "onFastForward": "()V",
        "onSeekTo": "(J)V",
        "onCustomAction": "(Ljava/lang/String;Landroid/os/Bundle;)V",
        "syncSession": "()V",
        "layout": "[I",
        "y": "Ljava/nio/ByteBuffer;",
        "u": "Ljava/nio/ByteBuffer;",
        "v": "Ljava/nio/ByteBuffer;",
        "insets": "(IIII)V",
        "artwork": "(Ljava/lang/String;[B)V",
        "decoder": "(II[B)Lapp/aerimusic/android/Avc;",
        "decode": "([BJ)J",
        "edit": "(ILjava/lang/String;)V",
        "label": "(Ljava/lang/String;)Ljava/lang/String;",
        "request": "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
    }
    for method, signature in signatures.items():
        pattern = rf"name\s*:\s*'{method}'\s+type\s*:\s*'{re.escape(signature)}'"
        require(re.search(pattern, classes), "Unexpected DEX signature for " + method)
    print("Manifest, DEX classes and native entry points OK", flush=True)
    sp.run(["cargo", "test", "--locked", "--manifest-path", repo / "android/tests/layout/Cargo.toml",
            "--target-dir", repo / "target/layout", "--", "--nocapture"], check=True)
    binary = Path(tmp) / "video_mobile"
    sp.run(["rustc", "--edition=2024", "--test", repo / "src/video_mobile.rs", "-o", binary], check=True)
    sp.run([binary], check=True)
    ecj = os.environ.get("ECJ_JAR")
    compiler = ["java", "-jar", ecj, "-proc:none", "-1.8"] if ecj else ["javac"]
    for name in ("SafeArea", "ArtworkSlot", "SessionState"):
        sp.run(compiler + ["-d", tmp, repo / f"android/java/app/aerimusic/android/{name}.java",
                           repo / f"android/tests/{name}Test.java"], check=True)
        sp.run(["java", "-cp", tmp, f"app.aerimusic.android.{name}Test"], check=True)
