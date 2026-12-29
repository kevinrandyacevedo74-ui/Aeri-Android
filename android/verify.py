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
architectures = {
    "arm64-v8a": ("aarch64-linux-android", "AArch64", "ELF64"),
    "armeabi-v7a": ("arm-linux-androideabi", "ARM", "ELF32"),
}


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def symbols(elf):
    lines = sp.check_output([llvm / "bin/llvm-nm", "-D", elf], text=True).splitlines()
    return [(p[-2], p[-1].split("@")[0]) for line in lines if len(p := line.split()) >= 2]


def exports(elf):
    return {name for kind, name in symbols(elf) if kind not in ("U", "w", "v")}


def check_elf(elf, abi):
    triple, machine, bits = architectures[abi]
    system = llvm / "sysroot/usr/lib" / triple / "28"
    info = sp.check_output([llvm / "bin/llvm-readelf", "-hlWd", elf], text=True)
    require(re.search(r"Machine:\s+" + machine + r"\s", info) and bits in info, f"Unexpected architecture in {elf}")
    loads = [line.split() for line in info.splitlines() if line.strip().startswith("LOAD ")]
    # The NDK r27d 32-bit C++ runtime targets ARM's 4 KiB pages.
    alignment = 4096 if abi == "armeabi-v7a" and elf.name == "libc++_shared.so" else 16384
    require(loads and all(int(row[-1], 16) >= alignment for row in loads), f"Unaligned {elf}")
    available = set()
    for name in re.findall(r"Shared library: \[(.*?)\]", info):
        lib = elf.parent / name
        available.update(exports(lib if lib.exists() else system / name))
    missing = {name for kind, name in symbols(elf) if kind == "U"} - available
    require(not missing, f"{elf.name}: unresolved on API 28: {sorted(missing)}")
    print(elf.name, abi, alignment, "byte alignment, required imports found on API 28")


sp.run([tools / "apksigner", "verify", "--verbose", apk], check=True)
sp.run([tools / "zipalign", "-c", "-P", "16", "4", apk], check=True)
manifest = sp.check_output([tools / "aapt", "dump", "badging", apk], text=True)
channel = "tv" if "application: label='Aeri TV'" in manifest else "mobile"
abis = list(architectures) if channel == "tv" else ["arm64-v8a"]
native_code = next(line for line in manifest.splitlines() if line.startswith("native-code:"))
require(set(re.findall(r"'([^']+)'", native_code)) == set(abis), "Unexpected ABI set")
for entry in ("package: name='app.aerimusic.android' versionCode='19' versionName='9.0.2-android.19'", "sdkVersion:'28'", "targetSdkVersion:'35'",
              "uses-feature-not-required: name='android.hardware.touchscreen'",
              "uses-feature-not-required: name='android.hardware.faketouch'",
              "uses-feature-not-required: name='android.software.leanback'",
              "banner='res/drawable/tv_banner.xml'",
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
    block = next((b for b in tree.split("      E: ") if f'=".{name}"' in b), None)
    require(block is not None, "Missing " + name)
    return block


# TV uses stateAlwaysHidden | adjustNothing. Mobile retains adjustResize.
mode = "0x33" if channel == "tv" else "0x10"
require("android:windowSoftInputMode(0x0101022b)=(type 0x11)" + mode in component("AeriActivity"),
        "Wrong launcher keyboard policy for " + channel)
private = "android:exported(0x01010010)=(type 0x12)0x0"
require(private in component("Playback") and "android:stopWithTask(0x0101036a)=(type 0x12)0x0" in component("Playback"),
        "Playback must receive task removal")
require(private in component("InstallResult"), "The installer callback must stay private")
require(private in component("UpdateFile") and private in component("UpdateActivity"), "Update handoff must stay private")
require("android.permission.BIND_JOB_SERVICE" in component("UpdateJob") and ":updates" in component("UpdateJob"),
        "Update job must be isolated from playback")
print("Task removal and private update components OK", flush=True)
aliases = [block.split("\n      E: ")[0] for block in tree.split("      E: activity-alias ")[1:]]
ids = "classic official smilering gear wave vinyl lyrics duet kawarp fluent".split()
require(len(aliases) == len(ids), "Unexpected launcher alias count")
icons = set()
for variant in ids:
    block = next((b for b in aliases if f'".Launcher_{variant}"' in b), "")
    for entry in ('".AeriActivity"', '"android.intent.action.MAIN"', '"android.intent.category.LAUNCHER"',
                  '"android.intent.category.LEANBACK_LAUNCHER"',
                  '"android.app.lib_name"', '"aeri"', "android:exported(0x01010010)=(type 0x12)0xffffffff"):
        require(entry in block, f"Missing launcher entry {entry} for {variant}")
    enabled = "0xffffffff" if variant == "classic" else "0x0"
    require("android:enabled(0x0101000e)=(type 0x12)" + enabled in block, "Invalid default launcher " + variant)
    icons.update(re.findall(r"android:icon\(.*?\)=@(0x[0-9a-f]+)", block))
require(len(icons) == len(ids), "Missing distinct launcher icons")
for item in ("android.permission.RECORD_AUDIO", "android.hardware.microphone"):
    require((item in manifest) == (channel == "mobile"), "Unexpected microphone declaration " + item)
print("Launcher aliases, TV banner, native library metadata and " + channel + " permissions OK", flush=True)

for path in sys.argv[2:]:
    previous = Path(path)
    old_manifest = sp.check_output([tools / "aapt", "dump", "badging", previous], text=True)
    version = re.search(r"package: name='app\.aerimusic\.android' versionCode='([0-9]+)'", old_manifest)
    require(version and int(version[1]) < 19, "Expected an older Android build")

    def certificate(path):
        info = sp.check_output([tools / "apksigner", "verify", "--print-certs", path], text=True)
        return re.findall(r"Signer #\d+ certificate SHA-256 digest: ([0-9a-f]{64})", info)

    current = certificate(apk)
    require(len(current) == 1 and current == certificate(previous), "APK certificate mismatch")
    print(f"app.aerimusic.android · versionCode {version[1]} → 19 · same certificate SHA-256", current[0], flush=True)

with TemporaryDirectory() as tmp:
    with ZipFile(apk) as package:
        require(package.testzip() is None, "Corrupt APK")
        for variant in ids[1:]:
            require(f"res/drawable/launcher_{variant}.png" in package.namelist(), "Missing icon " + variant)
        dex = Path(package.extract("classes.dex", tmp))
        for abi in abis:
            for name in ("libc++_shared.so", "libaeri.so"):
                check_elf(Path(package.extract(f"lib/{abi}/" + name, tmp)), abi)
    methods = {"ANativeActivity_onCreate", "android_main"}
    methods.update("Java_app_aerimusic_android_AeriActivity_" + name for name in ("command", "edit", "label", "insets"))
    for abi in abis:
        library = Path(tmp) / "lib" / abi / "libaeri.so"
        shader = library.read_bytes()
        numeric = b"#if defined(GL_FRAGMENT_PRECISION_HIGH) && GL_FRAGMENT_PRECISION_HIGH == 1"
        require(shader.count(numeric) == (2 if channel == "mobile" else 0), abi + " incorrect GLES variant")
        if channel == "tv":
            require(shader.count(b"#ifdef GL_FRAGMENT_PRECISION_HIGH") >= 2, abi + " missing TV shaders")
        require((b"Aeri TV: OpenGL ES 2 compatibility" in shader) == (channel == "tv"),
                abi + " incorrect TV renderer")
        del shader
        native = exports(library)
        require(not methods - native, f"Missing {abi} JNI exports: {methods - native}")
    asset = "Aeri-Android-TV.apk" if channel == "tv" else "Aeri-Android-arm64.apk"
    bytecode = dex.read_bytes()
    require(asset.encode() in bytecode, "Missing update channel " + asset)
    print("Update channel", asset, "OK")
    classes = sp.check_output([tools / "dexdump", dex], text=True)
    for name in ("PlaylistEditor", "AppLanguage", "InstallResult", "Route", "Connections", "Folder", "UpdateJob", "UpdateActivity", "Release", "Updates", "UpdateFile", "AeriActivity", "Launcher", "Launcher$Batch", "Playback", "Vault", "Keyboard", "Documents", "Avc", "Edges", "SafeArea", "ArtworkSlot", "SessionState"):
        require("Lapp/aerimusic/android/" + name + ";" in classes, "Missing class " + name)
    for symbol in (b"AeriActivity$Microphone;", b"/MusicTree;", b"android.permission.RECORD_AUDIO",
                   b"android.speech.action.RECOGNIZE_SPEECH", b"music-store", b"mic-access"):
        require((symbol in bytecode) == (channel == "mobile"), f"Wrong {channel} binding {symbol}")
    print("GLES shaders, microphone and music storage bindings OK", flush=True)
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
    if channel == "tv":
        for method in ("openMicrophone", "read", "close", "onRequestPermissionsResult"):
            del signatures[method]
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
    launcher = runpy.run_path(str(repo / "android/tests/launcher.py"))
    launcher["verify"](compiler, ids)
    runpy.run_path(str(repo / "android/tests/keyboard.py"))["verify"](compiler)
    runpy.run_path(str(repo / "android/tests/connections.py"))["verify"](compiler)
    runpy.run_path(str(repo / "android/tests/music_tree.py"))["verify"](compiler)
    runpy.run_path(str(repo / "android/tests/languages.py"))["verify"]()
    for name in ("SafeArea", "ArtworkSlot", "SessionState"):
        sp.run(compiler + ["-d", tmp, repo / f"android/java/app/aerimusic/android/{name}.java",
                           repo / f"android/tests/{name}Test.java"], check=True)
        sp.run(["java", "-cp", tmp, f"app.aerimusic.android.{name}Test"], check=True)

    java = repo / "android/java/app/aerimusic/android"
    tool = Path(tmp) / "variant"
    sp.run(["rustc", "--edition=2024", repo / "android/variant.rs", "-o", tool], check=True)
    sp.run([tool, channel, tmp, "metadata"], cwd=repo, check=True)
    incomplete = Path(tmp) / "incomplete.apk"
    with ZipFile(incomplete, "w") as sample:
        for abi in abis:
            sample.writestr(f"lib/{abi}/libaeri.so", b"player")
        if channel == "tv":
            sample.writestr("lib/arm64-v8a/libc++_shared.so", b"runtime")
    sp.run(compiler + ["-d", tmp, Path(tmp) / "Distribution.java", java / "Route.java", java / "Folder.java", java / "Release.java",
                       java / "MediaRate.java", java / "UpdateTransfer.java",
                       repo / "android/tests/MobileTest.java"], check=True)
    sp.run(["java", "-cp", tmp, "app.aerimusic.android.MobileTest", tmp, apk, channel, incomplete], check=True)
