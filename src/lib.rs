/// Resolve a byte offset in an original UTF-8 buffer using LSP-style coordinates.
pub fn position(source: &str, offset: usize) -> Option<(usize, usize)> {
    let prefix = source.get(..offset)?;
    let prefix = if source.as_bytes().get(offset) == Some(&b'\n') {
        prefix.strip_suffix('\r').unwrap_or(prefix)
    } else {
        prefix
    };
    let mut line = 0;
    let mut start = 0;
    let mut previous_cr = false;
    for (index, byte) in prefix.bytes().enumerate() {
        if byte == b'\r' || byte == b'\n' {
            if byte == b'\r' || !previous_cr {
                line += 1;
            }
            start = index + 1;
        }
        previous_cr = byte == b'\r';
    }
    Some((line, prefix[start..].encode_utf16().count()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_multibyte_boundaries_and_lines() {
        assert_eq!(position("😀\nβ", 1), None);
        assert_eq!(position("😀\nβ", 5), Some((1, 0)));
        assert_eq!(position("😀\nβ", 7), Some((1, 1)));
    }
}
