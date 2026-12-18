//! `read` gives the top-level members of a JSON block, each with its spans,
//! style and text.

use front_matter::{Fault, Style, Value, find, read};
use rstest::rstest;

/// The values of a source that must read.
#[track_caller]
fn values(source: &str) -> Vec<Value> {
    let block = find(source).unwrap_or_else(|| panic!("no block in {source:?}"));
    read(source, &block).unwrap_or_else(|fault| panic!("{source:?} does not read: {fault}"))
}

/// The fault of a source that must not read.
#[track_caller]
fn fault(source: &str) -> Fault {
    let block = find(source).unwrap_or_else(|| panic!("no block in {source:?}"));
    read(source, &block).expect_err("the block should not read")
}

#[test]
fn a_string_with_an_escape() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = ";;;\n{\"title\": \"Tab\\there\"}\n;;;\n";
    let values = values(source);
    assert_eq!(values[0].key, "title");
    assert_eq!(&source[values[0].key_span.clone()], "\"title\"");
    assert_eq!(values[0].style, Style::String);
    assert_eq!(&source[values[0].span.clone()], "\"Tab\\there\"");
    assert_eq!(values[0].text.as_deref(), Some("Tab\there"));
}

#[test]
fn every_kind_of_value_has_its_span() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = ";;;\n{ \"s\" : \"é\" , \"n\": -1.5e3, \"t\": true, \"f\": false, \"z\": null, \"a\": [1, {\"x\": [2]}], \"o\": {} , \"é\":\n \"é\"}\n;;;\n";
    let values = values(source);
    let found: Vec<(&str, &str, Style)> = values
        .iter()
        .map(|value| {
            (
                &source[value.key_span.clone()],
                &source[value.span.clone()],
                value.style.clone(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("\"s\"", "\"é\"", Style::String),
            ("\"n\"", "-1.5e3", Style::Other),
            ("\"t\"", "true", Style::Other),
            ("\"f\"", "false", Style::Other),
            ("\"z\"", "null", Style::Other),
            ("\"a\"", "[1, {\"x\": [2]}]", Style::Other),
            ("\"o\"", "{}", Style::Other),
            ("\"é\"", "\"é\"", Style::String),
        ]
    );
    assert!(
        values
            .iter()
            .filter(|value| value.style == Style::Other)
            .all(|value| value.text.is_none())
    );
}

#[test]
fn a_bare_object() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = "{\n  \"title\": \"Install\"\n}\nBody\n";
    let values = values(source);
    assert_eq!(&source[values[0].span.clone()], "\"Install\"");
    assert_eq!(values[0].text.as_deref(), Some("Install"));
}

#[test]
fn a_bare_object_after_a_byte_order_mark() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = "\u{feff}{\"title\": \"Install\"}\nBody\n";
    let values = values(source);
    assert_eq!(&source[values[0].key_span.clone()], "\"title\"");
    assert_eq!(&source[values[0].span.clone()], "\"Install\"");
}

#[test]
fn a_block_named_json() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = "---json\n{\"title\": \"Install\"}\n---\n";
    assert_eq!(values(source)[0].text.as_deref(), Some("Install"));
}

#[test]
fn windows_line_endings() {
    let source = ";;;\r\n{\r\n  \"title\": \"Install\"\r\n}\r\n;;;\r\n";
    let values = values(source);
    assert_eq!(&source[values[0].span.clone()], "\"Install\"");
}

#[test]
fn an_empty_object_has_no_value() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(values(";;;\n{}\n;;;\n"), []);
}

#[test]
fn data_after_a_fenced_object() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(fault(";;;\n{\"a\": \"b\"} 1\n;;;\n").line, 2);
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(fault(";;;\n{\"a\": \"b\"}\n{}\n;;;\n").line, 3);
}

#[test]
fn whitespace_after_a_fenced_object() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(values(";;;\n{\"a\": \"b\"} \t\n\n;;;\n").len(), 1);
}

#[test]
fn yaml_flow_syntax_is_a_fault() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(fault(";;;\n{title: Install}\n;;;\n").line, 2);
}

#[test]
fn a_top_level_that_is_no_object() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(fault(";;;\n[1]\n;;;\n").line, 2);
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(fault(";;;\n\"x\"\n;;;\n").line, 2);
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    assert_eq!(fault(";;;\n;;;\n").line, 2);
}

#[test]
fn a_syntax_error_names_its_line() {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = ";;;\n{\n  \"a\": 1,\n  \"b\": ,\n}\n;;;\nBody\n";
    let block = find(source).expect("a block");
    assert_eq!(&source[block.span.end..], "Body\n");
    assert_eq!(read(source, &block).expect_err("a fault").line, 4);
}

#[rstest]
fn a_fault_message_holds_no_position_of_the_parser(
    #[values(
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        ";;;\n{\"a\": \"b\"} 1\n;;;\n",
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        ";;;\n{title: Install}\n;;;\n",
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        ";;;\n[1]\n;;;\n",
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        ";;;\n{\n  \"a\": 1,\n  \"b\": ,\n}\n;;;\n",
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        ";;;\n{\"a\": 1,}\n;;;\n",
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        ";;;\n;;;\n"
    )]
    source: &str,
    #[values("line 0", "line", "column", "data pos", "path")] position: &str,
) {
    let message = fault(source).message;
    assert!(!message.is_empty(), "{source:?} has no message");
    assert!(
        !message.contains(position),
        "{source:?} gives {message:?}, which holds {position:?}"
    );
}

#[test]
fn a_byte_order_mark_changes_no_line() {
    assert_eq!(
        // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
        // ast-grep-ignore: no-escaped-newline
        fault("\u{feff};;;\n{\n\"é\": 1,\n\"b\": ,\n}\n;;;\n").line,
        4
    );
}
