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
/// Convert a UTF-16 editor position to the canonical UTF-8 byte offset.
/// Reject missing lines, columns beyond the line, and surrogate interiors.
/// For CRLF, the end-of-line position maps to the CR, never the LF.
pub fn byte_offset(source: &str, line: usize, column: usize) -> Option<usize> {
    let mut current_line = 0;
    let mut current_column = 0;
    let mut chars = source.char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        if current_line == line && current_column == column {
            return Some(offset);
        }
        if ch == '\r' || ch == '\n' {
            if current_line == line {
                return None;
            }
            if ch == '\r' && chars.peek().is_some_and(|&(_, c)| c == '\n') {
                chars.next();
            }
            current_line += 1;
            current_column = 0;
        } else {
            current_column += ch.len_utf16();
            if current_line == line && current_column > column {
                return None;
            }
        }
    }
    (current_line == line && current_column == column).then_some(source.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_rejects_noncanonical_coordinates() {
        let text = "a😀\r\nβ\r";
        assert_eq!(byte_offset(text, 0, 1), Some(1));
        assert_eq!(byte_offset(text, 0, 2), None);
        assert_eq!(byte_offset(text, 0, 3), Some(5));
        assert_eq!(position(text, 6), Some((0, 3)));
        assert_eq!(byte_offset(text, 1, 0), Some(7));
        assert_eq!(byte_offset(text, 1, 1), Some(9));
        assert_eq!(byte_offset(text, 2, 0), Some(10));
        assert_eq!(byte_offset(text, 2, 1), None);
        assert_eq!(byte_offset(text, 3, 0), None);
    }

    #[test]
    fn bounded_roundtrip_canonicalizes_crlf_interior() {
        fn check(text: &str) {
            for offset in 0..=text.len() {
                if let Some((line, column)) = position(text, offset) {
                    let canonical = if offset > 0
                        && text.as_bytes().get(offset - 1..=offset) == Some(b"\r\n")
                    {
                        offset - 1
                    } else {
                        offset
                    };
                    assert_eq!(byte_offset(text, line, column), Some(canonical));
                } else {
                    assert!(!text.is_char_boundary(offset));
                }
            }
        }
        fn visit(text: &mut String, depth: usize) {
            check(text);
            if depth > 0 {
                for ch in ['a', 'β', '😀', '\r', '\n'] {
                    text.push(ch);
                    visit(text, depth - 1);
                    text.pop();
                }
            }
        }
        visit(&mut String::new(), 5);
    }

    #[test]
    fn checks_multibyte_boundaries_and_lines() {
        assert_eq!(position("😀\nβ", 1), None);
        assert_eq!(position("😀\nβ", 5), Some((1, 0)));
        assert_eq!(position("😀\nβ", 7), Some((1, 1)));
    }
}
