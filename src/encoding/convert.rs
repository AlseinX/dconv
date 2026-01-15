// Character encoding conversion wrapper

use encoding_rs::Encoding;

/// Convert bytes from detected encoding to UTF-8 string
pub fn convert_to_utf8(bytes: &[u8], from_encoding: &str) -> anyhow::Result<String> {
    let encoding = Encoding::for_label(from_encoding.as_bytes())
        .ok_or_else(|| anyhow::anyhow!("Unsupported encoding: '{}'", from_encoding))?;

    let mut decoder = encoding.new_decoder();
    let mut utf8_bytes = vec![0u8; bytes.len() * 4]; // Worst case expansion
    let (_, _, _, _) = decoder.decode_to_utf8(bytes, &mut utf8_bytes, true);

    // Find actual length of decoded string
    let actual_len = utf8_bytes.iter().rposition(|&b| b != 0).map(|i| i + 1).unwrap_or(0);
    utf8_bytes.truncate(actual_len);

    String::from_utf8(utf8_bytes)
        .map_err(|e| anyhow::anyhow!("Invalid UTF-8 after conversion: {}", e))
}

/// Convert UTF-8 string to target encoding
pub fn convert_from_utf8(s: &str, to_encoding: &str) -> anyhow::Result<Vec<u8>> {
    let encoding = Encoding::for_label(to_encoding.as_bytes())
        .ok_or_else(|| anyhow::anyhow!("Unsupported encoding: '{}'", to_encoding))?;

    let mut encoder = encoding.new_encoder();
    let src_str = s;
    let mut encoded_bytes = vec![0u8; src_str.len() * 4]; // Worst case expansion
    let (_, _, _, _) = encoder.encode_from_utf8(src_str, &mut encoded_bytes, true);

    // Find actual length
    let actual_len = encoded_bytes.iter().rposition(|&b| b != 0).map(|i| i + 1).unwrap_or(0);
    encoded_bytes.truncate(actual_len);

    Ok(encoded_bytes)
}
