fn load_transaction_bytes(path: &str) -> Result<Vec<u8>> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read tx file: {}", path))?;

    // support either raw base64 or JSON { "transaction": "..." }
    let base64_tx = if raw.trim().starts_with('{') {
        let v: serde_json::Value = serde_json::from_str(&raw)?;
        v["transaction"]
            .as_str()
            .context("missing `transaction` field in JSON")?
            .to_string()
    } else {
        raw.trim().to_string()
    };

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_tx)
        .context("invalid base64 transaction")?;

    Ok(bytes)
}