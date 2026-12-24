//! A small reader for the YAML subset detekt configs use: block maps, block lists, `- key: value` items, flow
//! lists of scalars, quoted scalars and `#` comments.

/// A parsed YAML value; scalars stay text, the reader of a key decides the type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Yaml {
    /// A plain or quoted scalar, unquoted.
    Scalar(String),
    /// A block or flow list.
    List(Vec<Yaml>),
    /// A map, in file order.
    Map(Vec<(String, Yaml)>),
}

impl Yaml {
    /// The value under `key` when this is a map.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Yaml> {
        let Self::Map(entries) = self else {
            return None;
        };
        entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    /// The scalar text when this is a scalar.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Scalar(text) => Some(text),
            _ => None,
        }
    }

    /// The items when this is a list.
    #[must_use]
    pub fn as_list(&self) -> Option<&[Yaml]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }

    /// Lays `over` on this value: maps merge key by key, anything else is replaced.
    pub fn merge(&mut self, over: Yaml) {
        let (Self::Map(entries), Yaml::Map(more)) = (&mut *self, &over) else {
            *self = over;
            return;
        };
        for (name, value) in more {
            match entries.iter_mut().find(|(have, _)| have == name) {
                Some((_, slot)) => slot.merge(value.clone()),
                None => entries.push((name.clone(), value.clone())),
            }
        }
    }
}

/// One significant source line: its indentation and its text without the comment.
struct Line {
    indent: usize,
    text: String,
}

/// Parses `source`; an empty or comment-only file is an empty map.
#[must_use]
pub fn parse(source: &str) -> Yaml {
    let mut lines: Vec<Line> = source
        .lines()
        .filter_map(|raw| {
            let text = strip_comment(raw).trim_end().to_owned();
            let trimmed = text.trim_start();
            (!trimmed.is_empty()).then(|| Line {
                indent: text.len() - trimmed.len(),
                text: trimmed.to_owned(),
            })
        })
        .collect();
    let mut cursor = 0;
    block(&mut lines, &mut cursor, 0)
}

fn strip_comment(raw: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut previous = ' ';
    for (index, glyph) in raw.char_indices() {
        match quote {
            Some(open) if glyph == open => quote = None,
            None if glyph == '"' || glyph == '\'' => quote = Some(glyph),
            None if glyph == '#' && previous.is_whitespace() => {
                return raw.get(..index).unwrap_or(raw);
            }
            Some(_) | None => {}
        }
        previous = glyph;
    }
    raw
}

fn block(lines: &mut Vec<Line>, cursor: &mut usize, indent: usize) -> Yaml {
    let is_list = lines
        .get(*cursor)
        .is_some_and(|line| line.text == "-" || line.text.starts_with("- "));
    if is_list {
        list_block(lines, cursor, indent)
    } else {
        map_block(lines, cursor, indent)
    }
}

fn map_block(lines: &mut Vec<Line>, cursor: &mut usize, indent: usize) -> Yaml {
    let mut entries = Vec::new();
    while let Some(line) = lines.get(*cursor) {
        if line.indent != indent || line.text.starts_with("- ") {
            break;
        }
        let Some((key, rest)) = split_key(&line.text) else {
            *cursor += 1;
            continue;
        };
        let (key, rest) = (key.to_owned(), rest.to_owned());
        *cursor += 1;
        let value = if rest.is_empty() {
            nested(lines, cursor, indent)
        } else {
            scalar_or_flow(&rest)
        };
        entries.push((key, value));
    }
    Yaml::Map(entries)
}

/// The block below a `key:` line: more indented, or a list cursor the key's own indent.
fn nested(lines: &mut Vec<Line>, cursor: &mut usize, indent: usize) -> Yaml {
    let Some(next) = lines.get(*cursor) else {
        return Yaml::Map(Vec::new());
    };
    let is_same_indent_list = next.indent == indent && next.text.starts_with("- ");
    if next.indent > indent || is_same_indent_list {
        let inner = next.indent;
        return block(lines, cursor, inner);
    }
    Yaml::Map(Vec::new())
}

fn list_block(lines: &mut Vec<Line>, cursor: &mut usize, indent: usize) -> Yaml {
    let mut items = Vec::new();
    while let Some(line) = lines.get(*cursor) {
        if line.indent != indent || !(line.text == "-" || line.text.starts_with("- ")) {
            break;
        }
        let rest = line
            .text
            .get(1..)
            .unwrap_or_default()
            .trim_start()
            .to_owned();
        let offset = line.text.len() - rest.len();
        if split_key(&rest).is_some() && !rest.starts_with(['"', '\'', '[']) {
            // `- key: value` opens a map whose later keys sit under the first one.
            if let Some(line) = lines.get_mut(*cursor) {
                line.indent = indent + offset;
                line.text = rest;
            }
            items.push(map_block(lines, cursor, indent + offset));
            continue;
        }
        *cursor += 1;
        items.push(scalar_or_flow(&rest));
    }
    Yaml::List(items)
}

/// Splits `key: rest`; a colon inside quotes or without a following space is not a key.
fn split_key(text: &str) -> Option<(&str, &str)> {
    if text.starts_with(['"', '\'']) {
        return None;
    }
    let index = text
        .match_indices(':')
        .map(|(index, _)| index)
        .find(|&index| {
            text.get(index + 1..)
                .is_some_and(|after| after.is_empty() || after.starts_with(' '))
        })?;
    let key = text.get(..index)?.trim();
    let rest = text.get(index + 1..)?.trim();
    Some((key.trim_matches(['"', '\'']), rest))
}

fn scalar_or_flow(text: &str) -> Yaml {
    let Some(inner) = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    else {
        return Yaml::Scalar(unquote(text));
    };
    Yaml::List(
        split_flow(inner)
            .into_iter()
            .map(|item| Yaml::Scalar(unquote(item.trim())))
            .filter(|item| item.as_str().is_some_and(|text| !text.is_empty()))
            .collect(),
    )
}

fn split_flow(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut quote: Option<char> = None;
    let mut start = 0;
    for (index, glyph) in inner.char_indices() {
        match quote {
            Some(open) if glyph == open => quote = None,
            None if glyph == '"' || glyph == '\'' => quote = Some(glyph),
            None if glyph == ',' => {
                parts.push(inner.get(start..index).unwrap_or_default());
                start = index + 1;
            }
            Some(_) | None => {}
        }
    }
    parts.push(inner.get(start..).unwrap_or_default());
    parts
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = text
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.to_owned();
        }
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_maps_lists_and_list_items_with_keys() {
        let yaml = parse(
            "a:\n  b:\n    active: true\n    xs:\n      - \"1\"\n      - 2\n  c:\n    cs:\n      - value: \"A\"\n        reason: \"r # x\"\n      - value: B\n    f: [\"**/a.kt\", b]\n",
        );
        let outer = yaml.get("a").unwrap();
        let inner = outer.get("b").unwrap();
        assert_eq!(inner.get("active").unwrap().as_str(), Some("true"));
        assert_eq!(inner.get("xs").unwrap().as_list().unwrap().len(), 2);
        let items = outer
            .get("c")
            .unwrap()
            .get("cs")
            .unwrap()
            .as_list()
            .unwrap();
        assert_eq!(
            items.first().unwrap().get("reason").unwrap().as_str(),
            Some("r # x")
        );
        assert_eq!(
            items.get(1).unwrap().get("value").unwrap().as_str(),
            Some("B")
        );
        let flow = outer.get("c").unwrap().get("f").unwrap().as_list().unwrap();
        assert_eq!(flow.get(1).unwrap().as_str(), Some("b"));
    }

    #[test]
    fn merge_overlays_keys_and_replaces_lists() {
        let mut base = parse("s:\n  r:\n    active: true\n    n: 1\n");
        base.merge(parse("s:\n  r:\n    n: 2\n"));
        let rule = base.get("s").unwrap().get("r").unwrap();
        assert_eq!(rule.get("active").unwrap().as_str(), Some("true"));
        assert_eq!(rule.get("n").unwrap().as_str(), Some("2"));
    }
}
