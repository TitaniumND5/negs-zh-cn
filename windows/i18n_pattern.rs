//! Shared template grammar for the resource compiler and Windows UI.

#[derive(Debug, PartialEq, Eq)]
pub enum Part<'a> {
    Literal(&'a str),
    Argument(&'a str),
}

pub fn parts(mut rest: &str) -> impl Iterator<Item = Result<Part<'_>, &'static str>> {
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let end = rest.find(['{', '}']).unwrap_or(rest.len());
        if end > 0 {
            let (literal, suffix) = rest.split_at(end);
            rest = suffix;
            return Some(Ok(Part::Literal(literal)));
        }
        if rest.starts_with("{{") || rest.starts_with("}}") {
            let literal = &rest[..1];
            rest = &rest[2..];
            return Some(Ok(Part::Literal(literal)));
        }
        if rest.starts_with('{') {
            if let Some(close) = rest.find('}') {
                let name = &rest[1..close];
                if !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                    rest = &rest[close + 1..];
                    return Some(Ok(Part::Argument(name)));
                }
            }
        }
        rest = "";
        Some(Err("expected a named placeholder or an escaped brace"))
    })
}
