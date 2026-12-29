//! Keep upstream sources byte-for-byte on mobile and desktop. Some Android
//! TV GLES preprocessors define GL_FRAGMENT_PRECISION_HIGH without a numeric
//! value, causing P0001 in the compound #if on line 18 of the vertex shader.
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for file in ["vertex.glsl", "fragment.glsl"] {
        let path = format!("src/shader/{file}");
        println!("cargo:rerun-if-changed={path}");
        let mut source = fs::read_to_string(path).unwrap();
        if cfg!(feature = "android-tv") {
            const TEST: &str = "#if defined(GL_FRAGMENT_PRECISION_HIGH) && GL_FRAGMENT_PRECISION_HIGH == 1";
            assert_eq!(source.matches(TEST).count(), 1);
            source = source.replace(TEST, "#ifdef GL_FRAGMENT_PRECISION_HIGH");
        }
        fs::write(out.join(file), source).unwrap();
    }
}
