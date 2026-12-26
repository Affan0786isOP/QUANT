/// Changes only the whitespace of valid JSON, so key order and long numbers stay as written.
/// The caller must validate the input before calling this helper.
pub fn format_valid_json(s: &str, pretty: bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    let (mut text, mut escaped) = (false, false);
    let line = |out: &mut String, depth: usize| {
        if pretty {
            out.push('\n');
            out.extend(std::iter::repeat_n("  ", depth));
        }
    };
    for c in s.chars() {
        if text {
            out.push(c);
            text = escaped || c != '"';
            escaped = !escaped && c == '\\';
            continue;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        if matches!(c, '}' | ']') {
            depth = depth.saturating_sub(1);
            if !out.ends_with(['{', '[']) {
                line(&mut out, depth);
            }
        } else if out.ends_with(['{', '[']) {
            line(&mut out, depth);
        }
        out.push(c);
        match c {
            '"' => text = true,
            '{' | '[' => depth += 1,
            ',' => line(&mut out, depth),
            ':' if pretty => out.push(' '),
            _ => {}
        }
    }
    out
}
