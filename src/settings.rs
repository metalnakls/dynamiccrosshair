//! Comments and trailing commas in the Java mod's otherwise JSON settings.
//! Keep comment-like text inside strings and reject unterminated comments.
pub fn parse(input: &str) -> Option<super::Config> {
    let mut text = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut quoted = false;
    let mut comma = None;
    while let Some(c) = chars.next() {
        if quoted {
            text.push(c);
            match c {
                '\\' => text.push(chars.next()?),
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match (c, chars.peek()) {
            ('/', Some('/')) => {
                for ch in chars.by_ref() {
                    if matches!(ch, '\r' | '\n') {
                        break;
                    }
                }
                text.push(' ');
                continue;
            }
            ('/', Some('*')) => {
                chars.next();
                loop {
                    if chars.next()? == '*' && chars.next_if_eq(&'/').is_some() {
                        break;
                    }
                }
                text.push(' ');
                continue;
            }
            _ => {}
        }
        if matches!(c, '}' | ']') && let Some(i) = comma {
            text.truncate(i);
        }
        if !c.is_whitespace() {
            comma = (c == ',').then_some(text.len());
        }
        quoted = c == '"';
        text.push(c);
    }
    serde_json::from_str(&text).ok()
}
