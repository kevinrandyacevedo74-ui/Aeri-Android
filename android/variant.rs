//! Build-time Android distribution settings. The two APKs share the app ID,
//! version and signing key. Only their bundled ABIs and update channel differ.
use std::{env, fs, path::Path, process::Command};

struct Target {
    abi: &'static str,
    rust: &'static str,
    ndk: &'static str,
    clang: &'static str,
}

const ARM64: Target = Target {
    abi: "arm64-v8a",
    rust: "aarch64-linux-android",
    ndk: "aarch64-linux-android",
    clang: "aarch64-linux-android28",
};
const ARM32: Target = Target {
    abi: "armeabi-v7a",
    rust: "armv7-linux-androideabi",
    ndk: "arm-linux-androideabi",
    clang: "armv7a-linux-androideabi28",
};

struct Variant {
    asset: &'static str,
    targets: &'static [Target],
}

fn variant(name: &str) -> Variant {
    match name {
        "mobile" => Variant {
            asset: "Aeri-Android-arm64.apk",
            targets: &[ARM64],
        },
        "tv" => Variant {
            asset: "Aeri-Android-TV.apk",
            targets: &[ARM64, ARM32],
        },
        _ => panic!("Expected mobile or tv"),
    }
}

// The Android updater runs in a separate process, before Rust is loaded.
// Supply the same distribution settings to that process as build constants.
fn metadata(name: &str, variant: &Variant, work: &Path) {
    let mut manifest = fs::read_to_string("android/AndroidManifest.xml").unwrap();
    if name == "tv" {
        let label = r#"android:label="Aeri""#;
        assert!(manifest.contains(label));
        manifest = manifest.replacen(label, r#"android:label="Aeri TV""#, 1);
    }
    fs::write(work.join("AndroidManifest.xml"), manifest).unwrap();
    let abis: Vec<_> = variant.targets.iter().map(|t| t.abi).collect();
    let source = format!(
        "package app.aerimusic.android;\nfinal class Distribution {{\n    static final String APK = \"{}\";\n    static final String[] ABIS = {{{}}};\n}}\n",
        variant.asset,
        abis.iter()
            .map(|s| format!("{s:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    fs::write(work.join("Distribution.java"), source).unwrap();
}

fn native(t: &Target, work: &Path, build: bool) {
    let ndk = env::var("ANDROID_NDK_HOME").unwrap();
    let tools = Path::new(&ndk).join("toolchains/llvm/prebuilt/linux-x86_64");
    let sysroot = tools.join("sysroot");
    let bin = tools.join("bin");
    let cc = bin.join(format!("{}-clang", t.clang));
    if build {
        let resource = Command::new(bin.join("clang"))
            .arg("-print-resource-dir")
            .output()
            .unwrap();
        assert!(resource.status.success());
        let flags = format!(
            "--sysroot={0} -I{0}/usr/include/{1} -resource-dir={2}",
            sysroot.display(),
            t.ndk,
            String::from_utf8(resource.stdout).unwrap().trim()
        );
        let key = t.rust.replace('-', "_");
        let cargo = format!("CARGO_TARGET_{}", key.to_uppercase());
        let status = Command::new("cargo")
            .args([
                "build",
                "--locked",
                "--lib",
                "--target",
                t.rust,
                "--profile",
                "apk",
            ])
            .env(format!("CC_{key}"), &cc)
            .env(
                format!("CXX_{key}"),
                bin.join(format!("{}-clang++", t.clang)),
            )
            .env(format!("AR_{key}"), bin.join("llvm-ar"))
            .env(format!("BINDGEN_EXTRA_CLANG_ARGS_{key}"), flags)
            .env(format!("{cargo}_LINKER"), &cc)
            .env(
                format!("{cargo}_RUSTFLAGS"),
                "-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-lc++_shared",
            )
            .status()
            .unwrap();
        assert!(status.success(), "Failed to build {}", t.rust);
    }
    let target = env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| "target".into());
    let dest = work.join("lib").join(t.abi);
    fs::create_dir_all(&dest).unwrap();
    fs::copy(
        Path::new(&target).join(t.rust).join("apk/libaeri.so"),
        dest.join("libaeri.so"),
    )
    .unwrap();
    fs::copy(
        sysroot.join("usr/lib").join(t.ndk).join("libc++_shared.so"),
        dest.join("libc++_shared.so"),
    )
    .unwrap();
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let [_, name, dir, mode] = args.as_slice() else {
        panic!("variant mobile|tv DIR build|metadata|stage")
    };
    let variant = variant(name);
    let work = Path::new(dir);
    metadata(name, &variant, work);
    match mode.as_str() {
        "metadata" => (),
        "build" | "stage" => {
            for t in variant.targets {
                native(t, work, mode == "build");
            }
        }
        _ => panic!("Unknown packaging mode"),
    }
}
