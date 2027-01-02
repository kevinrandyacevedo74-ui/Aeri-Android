"""Static APK and native ABI checks, plus Aeri's host-side layout tests."""
import os
from pathlib import Path
import re
import runpy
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
for entry in ("package: name='app.aerimusic.android' versionCode='28' versionName='10.5.2-android.28'", "sdkVersion:'28'", "targetSdkVersion:'35'", "native-code: 'arm64-v8a'",
              "uses-permission: name='android.permission.RECORD_AUDIO'",
              "uses-feature-not-required: name='android.hardware.microphone'",
              "uses-permission: name='android.permission.INTERNET'"):
    require(entry in manifest, "Missing manifest entry " + entry)

# aapt badging omits launcher aliases. Check the compiled manifest itself.
tree = sp.check_output([tools / "aapt", "dump", "xmltree", apk, "AndroidManifest.xml"], text=True)
for entry in ("android.permission.ACCESS_NETWORK_STATE", "android.permission.RECEIVE_BOOT_COMPLETED",
              "android.permission.POST_NOTIFICATIONS", "android.permission.REQUEST_INSTALL_PACKAGES",
              "android.permission.UPDATE_PACKAGES_WITHOUT_USER_ACTION", "android.permission.BIND_JOB_SERVICE", "app.aerimusic.android.update", ":updates"):
    require(entry in tree, "Missing Android update or network declaration " + entry)
for entry in ("android.permission.MANAGE_EXTERNAL_STORAGE", "android.permission.WRITE_EXTERNAL_STORAGE"):
    require(entry not in tree, "Unexpected storage permission " + entry)
def component(name):
    block = next((b for b in tree.split("\n      E: ") if f'=".{name}"' in b), None)
    require(block is not None, "Missing " + name)
    return block


private = "android:exported(0x01010010)=(type 0x12)0x0"
require(private in component("Playback") and "android:stopWithTask(0x0101036a)=(type 0x12)0x0" in component("Playback"),
        "Playback must receive task removal")
require(private in component("InstallResult"), "The installer callback must stay private")
require(private in component("UpdateFile") and private in component("UpdateActivity"), "Update handoff must stay private")
require("android.permission.BIND_JOB_SERVICE" in component("UpdateJob") and ":updates" in component("UpdateJob"),
        "Update job must be isolated from playback")
print("Task removal and private update components OK", flush=True)
entry = component("IconEntry")
require(private in entry and 'android:taskAffinity(0x01010012)=""' in entry
        and "android:noHistory(0x0101022d)=(type 0x12)0xffffffff" in entry,
        "The transient icon entry must be private and separate from playback")
mode = re.search(r"android:configChanges\(.*?\)=\(type 0x1[01]\)(0x[0-9a-f]+)", component("AeriActivity"))
require(mode and int(mode[1], 16) & 0x200, "Activity must handle uiMode changes")
require('"android.app.lib_name"' in component("AeriActivity") and '"aeri"' in component("AeriActivity"),
        "Missing native library on stable playback activity")
aliases = [block.split("\n      E: ")[0] for block in tree.split("      E: activity-alias ")[1:]]
ids = "classic official smilering gear wave vinyl lyrics duet kawarp fluent aurora orbit pulse prisma note_white note_black white_on_red black_on_red".split()
require(len(aliases) == len(ids), "Unexpected launcher alias count")
icons = set()
for variant in ids:
    block = next((b for b in aliases if f'".Launcher_{variant}"' in b), "")
    for entry in ('".IconEntry"', '"android.intent.action.MAIN"', '"android.intent.category.LAUNCHER"',
                  "android:exported(0x01010010)=(type 0x12)0xffffffff"):
        require(entry in block, f"Missing launcher entry {entry} for {variant}")
    enabled = "0xffffffff" if variant == "classic" else "0x0"
    require("android:enabled(0x0101000e)=(type 0x12)" + enabled in block, "Invalid default launcher " + variant)
    icons.update(re.findall(r"android:icon\(.*?\)=@(0x[0-9a-f]+)", block))
require(len(icons) == len(ids), "Missing distinct launcher icons")
print("Launcher aliases, native library metadata and microphone permissions OK", flush=True)

for path in sys.argv[2:]:
    previous = Path(path)
    old_manifest = sp.check_output([tools / "aapt", "dump", "badging", previous], text=True)
    version = re.search(r"package: name='app\.aerimusic\.android' versionCode='([0-9]+)'", old_manifest)
    require(version and int(version[1]) < 28, "Expected an older Android build")

    def certificate(path):
        info = sp.check_output([tools / "apksigner", "verify", "--print-certs", path], text=True)
        return re.findall(r"Signer #\d+ certificate SHA-256 digest: ([0-9a-f]{64})", info)

    current = certificate(apk)
    require(len(current) == 1 and current == certificate(previous), "APK certificate mismatch")
    print(f"app.aerimusic.android · versionCode {version[1]} → 28 · same certificate SHA-256", current[0], flush=True)

with TemporaryDirectory() as tmp:
    with ZipFile(apk) as package:
        require(package.testzip() is None, "Corrupt APK")
        for variant in ids[1:]:
            require(f"res/drawable/launcher_{variant}.png" in package.namelist(), "Missing icon " + variant)
        dex = Path(package.extract("classes.dex", tmp))
        for name in ("libc++_shared.so", "libaeri.so"):
            check_elf(Path(package.extract("lib/arm64-v8a/" + name, tmp)))
    native = exports(Path(tmp) / "lib/arm64-v8a/libaeri.so")
    methods = {"ANativeActivity_onCreate", "android_main"}
    methods.update("Java_app_aerimusic_android_AeriActivity_" + name for name in ("command", "edit", "label", "insets"))
    require(not methods - native, f"Missing JNI exports: {methods - native}")
    classes = sp.check_output([tools / "dexdump", dex], text=True)
    for name in ("PlaylistEditor", "AppLanguage", "InstallResult", "Route", "Connections", "Folder", "UpdateJob", "UpdateActivity", "Release", "Updates", "UpdatePackage", "UpdateFile", "AeriActivity", "AeriActivity$Microphone", "IconEntry", "Launcher", "Launcher$Batch", "Playback", "Vault", "Keyboard", "Documents", "Avc", "Edges", "SafeArea", "ArtworkSlot", "SessionState"):
        require("Lapp/aerimusic/android/" + name + ";" in classes, "Missing class " + name)
    signatures = {
        "onStartJob": "(Landroid/app/job/JobParameters;)Z",
        "onStopJob": "(Landroid/app/job/JobParameters;)Z",
        "onTaskRemoved": "(Landroid/content/Intent;)V",
        "onCapabilitiesChanged": "(Landroid/net/Network;Landroid/net/NetworkCapabilities;)V",
        "onActivityResult": "(IILandroid/content/Intent;)V",
        "performEditorAction": "(I)Z",
        "performContextMenuAction": "(I)Z",
        "sendKeyEvent": "(Landroid/view/KeyEvent;)Z",
        "commitText": "(Ljava/lang/CharSequence;I)Z",
        "openMicrophone": "()Lapp/aerimusic/android/AeriActivity$Microphone;",
        "read": "([S)I",
        "close": "()V",
        "onRequestPermissionsResult": "(I[Ljava/lang/String;[I)V",
        "onPictureInPictureModeChanged": "(ZLandroid/content/res/Configuration;)V",
        "nightMode": "()I",
        "light": "(Z)V",
        "current": "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;",
        "select": "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;",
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
            "--target-dir", Path(os.environ.get("AERI_TEST_TARGET", repo / "target/layout")), "--", "--nocapture"], check=True)
    binary = Path(tmp) / "video_mobile"
    sp.run(["rustc", "--edition=2024", "--test", repo / "src/video_mobile.rs", "-o", binary], check=True)
    sp.run([binary], check=True)
    ecj = os.environ.get("ECJ_JAR")
    compiler = ["java", "-jar", ecj, "-proc:none", "-1.8"] if ecj else ["javac"]
    launcher = runpy.run_path(str(repo / "android/tests/launcher.py"))
    launcher["verify"](compiler, ids)
    runpy.run_path(str(repo / "android/tests/update_package.py"))["verify"](
        compiler, apk, "v" + re.search(r"versionName='([^']+)'", manifest)[1])
    runpy.run_path(str(repo / "android/tests/keyboard.py"))["verify"](compiler)
    runpy.run_path(str(repo / "android/tests/connections.py"))["verify"](compiler)
    runpy.run_path(str(repo / "android/tests/music_tree.py"))["verify"](compiler)
    runpy.run_path(str(repo / "android/tests/languages.py"))["verify"]()
    for name in ("SafeArea", "ArtworkSlot", "SessionState"):
        sp.run(compiler + ["-d", tmp, repo / f"android/java/app/aerimusic/android/{name}.java",
                           repo / f"android/tests/{name}Test.java"], check=True)
        sp.run(["java", "-cp", tmp, f"app.aerimusic.android.{name}Test"], check=True)

    java = repo / "android/java/app/aerimusic/android"
    sp.run(compiler + ["-d", tmp, java / "Route.java", java / "Folder.java", java / "Release.java",
                       java / "MediaRate.java", java / "UpdateTransfer.java",
                       repo / "android/tests/MobileTest.java"], check=True)
    incomplete = Path(tmp) / "incomplete.zip"
    with ZipFile(incomplete, "w") as broken:
        broken.writestr("lib/arm64-v8a/libaeri.so", b"stub")
    sp.run(["java", "-cp", tmp, "app.aerimusic.android.MobileTest", tmp, apk, incomplete], check=True)
