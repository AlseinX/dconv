// Character encoding detection wrapper

/// Detect character encoding from bytes
///
/// Returns encoding name (e.g., "utf-8", "gbk", "big5")
///
/// # Errors
///
/// Returns an error if encoding cannot be reliably detected from the byte stream.
/// User must explicitly specify encoding via -e flag when detection fails.
pub fn detect_encoding(bytes: &[u8]) -> anyhow::Result<String> {
    // Simple heuristic detection for common CJK encodings
    // Check for UTF-8 BOM
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Ok("utf-8".to_string());
    }

    // Check for UTF-16 BE BOM
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return Ok("utf-16be".to_string());
    }

    // Check for UTF-16 LE BOM
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return Ok("utf-16le".to_string());
    }

    // Try to detect UTF-8 validity
    if std::str::from_utf8(bytes).is_ok() {
        // Valid UTF-8 detected
        return Ok("utf-8".to_string());
    }

    // Cannot determine encoding - fail explicitly rather than guessing
    Err(anyhow::anyhow!(
        "Cannot detect file encoding automatically. \
        Please specify encoding explicitly with -e flag. \
        Supported encodings: utf-8, utf-16, gbk, big5, etc."
    ))
}

/// Detect encoding with explicit default if detection fails
///
/// This is a convenience function that allows callers to provide a fallback
/// encoding when automatic detection fails. The default encoding is only
/// used if the caller explicitly provides it.
pub fn detect_encoding_with_default(bytes: &[u8], default: &str) -> String {
    detect_encoding(bytes).unwrap_or_else(|_| default.to_string())
}


