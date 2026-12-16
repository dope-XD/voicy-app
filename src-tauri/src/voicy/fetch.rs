//! Downloads for the models Voicy fetches on its own (the formatter, the
//! voice model). Every file is checked against a pinned sha256, so a broken
//! or tampered download is never used.

use std::path::Path;
use std::time::Duration;

/// Streams `url` to `path` while hashing it. On a digest mismatch the file is
/// removed and an error returned.
pub async fn download(url: &str, sha256: &str, path: &Path) -> Result<(), String> {
    use futures_util::StreamExt;
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncWriteExt;

    let resp = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("download failed: {e}"))?;
    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut body = resp.bytes_stream();
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(|e| format!("download failed: {e}"))?;
        hash.update(&chunk);
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);
    let got = format!("{:x}", hash.finalize());
    if got != sha256 {
        let _ = tokio::fs::remove_file(path).await;
        return Err(format!("download is corrupt (sha256 {got})"));
    }
    Ok(())
}
