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
for entry in ("sdkVersion:'28'", "targetSdkVersion:'35'", "native-code: 'arm64-v8a'",
              "launchable-activity: name='app.aerimusic.android.AeriActivity'",
              "uses-permission: name='android.permission.INTERNET'"):
    require(entry in manifest, "Missing manifest entry " + entry)

with TemporaryDirectory() as tmp:
    with ZipFile(apk) as package:
        require(package.testzip() is None, "Corrupt APK")
        dex = Path(package.extract("classes.dex", tmp))
        for name in ("libc++_shared.so", "libaeri.so"):
            check_elf(Path(package.extract("lib/arm64-v8a/" + name, tmp)))
    native = exports(Path(tmp) / "lib/arm64-v8a/libaeri.so")
    methods = {"ANativeActivity_onCreate", "android_main"}
    methods.update("Java_app_aerimusic_android_AeriActivity_" + name for name in ("command", "edit", "label"))
    require(not methods - native, f"Missing JNI exports: {methods - native}")
    classes = sp.check_output([tools / "dexdump", dex], text=True)
    for name in ("AeriActivity", "Playback", "Vault", "Keyboard", "Documents"):
        require("Lapp/aerimusic/android/" + name + ";" in classes, "Missing class " + name)
    signatures = {
        "command": "(Ljava/lang/String;J)V",
        "edit": "(ILjava/lang/String;)V",
        "label": "(Ljava/lang/String;)Ljava/lang/String;",
        "request": "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
    }
    for method, signature in signatures.items():
        pattern = rf"name\s*:\s*'{method}'\s+type\s*:\s*'{re.escape(signature)}'"
        require(re.search(pattern, classes), "Unexpected DEX signature for " + method)
    print("Manifest, DEX classes and native entry points OK", flush=True)
    binary = Path(tmp) / "layout-test"
    sp.run(["rustc", "--edition=2024", "--test", repo / "src/ui/responsive.rs", "-o", binary], check=True)
    sp.run([binary], check=True)
