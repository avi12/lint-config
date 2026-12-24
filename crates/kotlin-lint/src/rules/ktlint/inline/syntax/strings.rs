//! The part of the lexer that reads the text and the templates of a string.

use super::lexer::{Lexer, Scope, is_word_character, length_while};
use super::token::Kind;

/// The quote of a raw string.
const RAW_QUOTE: &str = "\"\"\"";
/// The quote of a plain string.
const QUOTE: &str = "\"";
/// The length of `\u0000`.
const UNICODE_ESCAPE_LENGTH: usize = 6;

impl Lexer<'_> {
    /// Reads the quote that opens a string, and the `$$` before it; whether there is one here.
    pub(super) fn open_quote(&mut self) -> bool {
        let dollars = length_while(self.rest(), |symbol| symbol == '$');
        let quoted = self.rest().get(dollars..).unwrap_or_default();
        if !quoted.starts_with(QUOTE) {
            return false;
        }
        let quote = if quoted.starts_with(RAW_QUOTE) {
            RAW_QUOTE
        } else {
            QUOTE
        };
        if dollars > 0 {
            self.push(Kind::Literal, dollars);
        }
        self.scopes.push(Scope::String {
            quote,
            dollars: dollars.max(1),
        });
        self.push(Kind::OpenQuote, quote.len());
        true
    }

    /// Reads one part of a string that ends at `quote` and whose templates start with so many `dollars`.
    pub(super) fn string_part(&mut self, quote: &'static str, dollars: usize) {
        let rest = self.rest();
        if let Some(after) = rest.strip_prefix(quote) {
            // more quotes than close a raw string belong to its text
            let is_text = quote == RAW_QUOTE && after.starts_with('"');
            if is_text {
                self.push(Kind::Text, 1);
                return;
            }
            self.push(Kind::CloseQuote, quote.len());
            self.scopes.pop();
            return;
        }
        if rest.starts_with('$') {
            self.dollars(dollars);
            return;
        }
        let is_plain = quote == QUOTE;
        if is_plain && rest.starts_with('\\') {
            self.push(Kind::Escape, escape_length(rest));
            return;
        }
        if is_plain && rest.starts_with('\n') {
            // a string left open ends with its line
            self.scopes.pop();
            return;
        }
        let is_text = |symbol: char| !matches!(symbol, '\n' | '"' | '\\' | '$');
        self.push(Kind::Text, length_while(rest, is_text).max(1));
    }

    /// Reads a run of `$`: text, but for the last ones when a template follows.
    fn dollars(&mut self, wanted: usize) {
        let rest = self.rest();
        let count = length_while(rest, |symbol| symbol == '$');
        let after = rest.get(count..).unwrap_or_default();
        let is_code = after.starts_with('{');
        let is_name = after
            .starts_with(|symbol: char| symbol == '`' || symbol == '_' || symbol.is_alphabetic());
        let is_template = count >= wanted && (is_code || is_name);
        if !is_template {
            self.push(Kind::Text, count);
            return;
        }
        if count > wanted {
            self.push(Kind::Text, count - wanted);
        }
        if is_code {
            self.push(Kind::TemplateStart, wanted + 1);
            self.scopes.push(Scope::Template(1));
            return;
        }
        let length = match after.strip_prefix('`') {
            Some(quoted) => quoted.find('`').map_or(after.len(), |end| end + 2),
            None => length_while(after, is_word_character),
        };
        self.push(Kind::ShortTemplate, wanted + length);
    }
}

fn escape_length(rest: &str) -> usize {
    let is_unicode = rest.starts_with("\\u") && rest.is_char_boundary(UNICODE_ESCAPE_LENGTH);
    if is_unicode {
        return UNICODE_ESCAPE_LENGTH;
    }
    let escaped = rest.chars().nth(1).map_or(0, char::len_utf8);
    1 + escaped
}
