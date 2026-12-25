//! Kotlin that tree-sitter-kotlin-ng misreads, rewritten before it parses.
//!
//! Each module finds one misreading and puts other characters in its place. Every one is replaced by exactly one
//! other, so the byte offsets of the tree still fit the real text, which is what the rules read. The rows of the tree do
//! not: a line break may have become a space, so ask `SourceFile::row_of` for the line of an offset.

mod bodies;
mod constructors;
mod delegation;
mod dollars;
mod modifiers;
mod names;
mod scanner;

use std::borrow::Cow;

/// ASCII characters to write over others, by byte offset.
#[derive(Default)]
struct Edits(Vec<(usize, char)>);

impl Edits {
    fn put(&mut self, offset: usize, character: char) {
        self.0.push((offset, character));
    }
}

/// The text to parse: `text` itself, or a copy of the same length the grammar can read.
pub(crate) fn readable(text: &str) -> Cow<'_, str> {
    let mut edits = Edits::default();
    names::hide(text, &mut edits);
    constructors::join(text, &mut edits);
    modifiers::replace(text, &mut edits);
    delegation::split(text, &mut edits);
    bodies::end_members(text, &mut edits);
    dollars::hide(text, &mut edits);
    if edits.0.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut copy = text.to_owned();
    let mut buffer = [0; 4];
    for (offset, character) in edits.0 {
        let is_ascii = copy.as_bytes().get(offset).is_some_and(u8::is_ascii);
        if is_ascii && character.is_ascii() {
            copy.replace_range(offset..=offset, character.encode_utf8(&mut buffer));
        }
    }
    Cow::Owned(copy)
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

/// Where the word that starts at `start` ends; `start` itself when none does.
fn word_end(bytes: &[u8], start: usize) -> usize {
    let rest = bytes.get(start..).unwrap_or_default();
    start + rest.iter().take_while(|byte| is_word(**byte)).count()
}

#[cfg(test)]
mod tests {
    use super::readable;

    #[test]
    fn names_are_hidden_and_keywords_stay() {
        assert_eq!(readable("val open = open(data)"), "val Open = Open(Data)");
        assert_eq!(
            readable("fun f(by: Int) = it.data"),
            "fun f(By: Int) = it.Data"
        );
        for kept in [
            "open class Door",
            "private val size by lazy { 1 }",
            "val run: suspend () -> Unit",
            "data class Point(val x: Int)",
            "override @Test fun f() {}",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn a_variable_called_like_an_accessor_is_hidden() {
        assert_eq!(readable("if (bit and set != 0)"), "if (bit and Set != 0)");
        assert_eq!(readable("set = get or 1"), "Set = Get or 1");
        for kept in [
            "  get() = 1",
            "  private set\n",
            "  set (value) { }",
            "  internal set // why",
            "@get:Rule val x = 1",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn a_name_that_starts_like_an_operator_is_hidden() {
        assert_eq!(readable("in1.close()"), "In1.close()");
        assert_eq!(readable("input.close()"), "input.close()");
    }

    #[test]
    fn a_constructor_joins_the_line_of_its_class() {
        assert_eq!(
            readable("class A<T>\ninternal actual constructor(x: T)"),
            "class A<T> internal actual constructor(x: T)"
        );
        assert_eq!(
            readable("class A\r\n@B(\"(\")\r\n@C constructor()"),
            "class A  @B(\"(\")  @C constructor()"
        );
        for kept in [
            "class A\ninternal class B",
            "class A\n// why\nconstructor()",
            "// class A\nprivate constructor()",
            "A::class\ninternal constructor()",
            "\"class A\nconstructor\"",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn a_delegation_before_a_class_body_reads_as_a_supertype() {
        assert_eq!(
            readable("class A(b: B) : C<D> by x, B by b.c() {\n}"),
            "class A(b: B) : C<D> by x, B ,  b.c() {\n}"
        );
        for kept in [
            "class A : B by c\nval x by lazy { 1 }",
            "class A {\n  val x: B by lazy { 1 }\n}",
            "class A\nval x by lazy { 1 }",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn a_modifier_misread_after_an_annotation_gets_a_stand_in() {
        assert_eq!(
            readable("@A(\"x\")\nconst val SIZE = 1"),
            "@A(\"x\")\nfinal val SIZE = 1"
        );
        assert_eq!(readable("@A @B actual fun f()"), "@A @B public fun f()");
        assert_eq!(readable("@A data object B"), "@A open object B");
        assert_eq!(readable("@A\nactual\nfun f()"), "@A\npublic\nfun f()");
        for kept in [
            "@A private const val X = 1",
            "@A data class B(val x: Int)",
            "return@map expect to one",
            "@A actual to one",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn a_string_with_an_interpolation_prefix_reads_as_a_plain_one() {
        assert_eq!(
            readable("x($$\"\"\"a $b ${c} $${d}\"\"\")"),
            "x(  \"\"\"a _b _{c} _${d}\"\"\")"
        );
        assert_eq!(readable("$$\"$a\" + \"$a\""), "  \"_a\" + \"$a\"");
        for kept in [
            "\"costs $$\"",
            "f(\"costs $$\", \"$x\")",
            "f(\"\"\"costs $$\"\"\", \"$x\", \"\"\"a\"\"\")",
            "// costs $$\"$x\"",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn a_member_on_the_line_of_the_closing_brace_ends_with_a_semicolon() {
        assert_eq!(
            readable("class A { val x = '}' }"),
            "class A { val x = '}';}"
        );
        assert_eq!(
            readable("interface A<T : (B) -> C> { fun f() { \"${b(\"}\")} }\" } }"),
            "interface A<T : (B) -> C> { fun f() { \"${b(\"}\")} }\" };}"
        );
        assert_eq!(
            readable("class A /* { */ (val x: B) { // }\n  var y = 1 /* } */ }"),
            "class A /* { */ (val x: B) { // }\n  var y = 1 /* } */;}"
        );
        for kept in [
            "class A { }",
            "class A {\n  val x = 1\n  }",
            "class A\nval x = f { 1 }",
            "class A { val x = 1; }",
            "class A { val x = 1",
        ] {
            assert_eq!(readable(kept), kept);
        }
    }

    #[test]
    fn quotes_in_a_header_do_not_hide_its_end() {
        assert_eq!(
            readable("class A(val a: Char = '\"', val b: String = \"\"\"a\"b\"\"\") : B by c {\n}"),
            "class A(val a: Char = '\"', val b: String = \"\"\"a\"b\"\"\") : B ,  c {\n}"
        );
    }
}
