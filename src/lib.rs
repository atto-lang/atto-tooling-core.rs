/// Resolve a byte offset in an original UTF-8 buffer using LSP-style coordinates.
pub fn position(source: &str, offset: usize) -> Option<(usize, usize)> {
    let prefix = source.get(..offset)?;
    let line = prefix.bytes().filter(|&b| b == b'\n').count();
    let column = prefix.rsplit('\n').next()?.encode_utf16().count();
    Some((line, column))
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
