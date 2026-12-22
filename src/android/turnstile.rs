pub fn obtain(_: std::path::PathBuf) -> anyhow::Result<String> {
    let token = crate::android::call("lyrics", "https://lyrics.api.dacubeking.com/challenge")?;
    anyhow::ensure!(!token.is_empty(), "lyrics verification cancelled");
    Ok(token)
}
