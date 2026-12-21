use super::*;

fn kept(text: &str) -> Vec<&str> {
    outside(text.lines()).collect()
}

fn has(lines: &[&str], line: &str) -> bool {
    lines.contains(&line)
}

#[test]
fn text_without_fences_passes_through() {
    assert_eq!(kept("a\nb\nc"), ["a", "b", "c"]);
}

#[test]
fn empty_input_yields_nothing() {
    assert!(kept("").is_empty());
}

#[test]
fn backtick_fence_hides_its_content() {
    let lines = kept("before\n```\n## Deferred\ncode\n```\nafter");
    assert!(has(&lines, "before"));
    assert!(has(&lines, "after"));
    assert!(!has(&lines, "## Deferred"));
    assert!(!has(&lines, "code"));
}

#[test]
fn tilde_fence_hides_its_content() {
    let lines = kept("before\n~~~\n## Deferred\n~~~\nafter");
    assert!(has(&lines, "before"));
    assert!(has(&lines, "after"));
    assert!(!has(&lines, "## Deferred"));
}

#[test]
fn info_string_after_opener_still_opens() {
    let lines = kept("```rust\nhidden\n```\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn four_backticks_hold_three() {
    let lines = kept("````\n```\nhidden\n```\n````\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn shorter_closer_does_not_close() {
    let lines = kept("````\nhidden\n```\nstill hidden\n````\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(!has(&lines, "still hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn longer_closer_closes() {
    let lines = kept("```\nhidden\n`````\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn closer_with_trailing_text_does_not_close() {
    let lines = kept("```\nhidden\n``` text\nstill hidden\n```\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(!has(&lines, "still hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn closer_with_trailing_spaces_and_tabs_closes() {
    let lines = kept("```\nhidden\n```  \t\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn four_space_indent_does_not_open() {
    let lines = kept("    ```\nvisible\n    ```");
    assert!(has(&lines, "visible"));
}

#[test]
fn three_space_indent_opens() {
    let lines = kept("   ```\nhidden\n   ```\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn closer_may_be_indented_up_to_three_spaces() {
    let lines = kept("```\nhidden\n   ```\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn two_backticks_do_not_open() {
    let lines = kept("``\nvisible\n``");
    assert!(has(&lines, "visible"));
}

#[test]
fn unclosed_fence_runs_to_the_end() {
    let lines = kept("before\n```\nhidden\nalso hidden\n");
    assert!(has(&lines, "before"));
    assert!(!has(&lines, "hidden"));
    assert!(!has(&lines, "also hidden"));
}

#[test]
fn mixed_characters_do_not_close() {
    let lines = kept("```\nhidden\n~~~\nstill hidden\n```\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(!has(&lines, "still hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn tilde_fence_is_not_closed_by_backticks() {
    let lines = kept("~~~\nhidden\n```\nstill hidden\n~~~\nafter");
    assert!(!has(&lines, "hidden"));
    assert!(!has(&lines, "still hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn opener_inside_a_fence_does_not_nest() {
    let lines = kept("```\n~~~\nhidden\n```\nafter\n");
    assert!(!has(&lines, "hidden"));
    assert!(has(&lines, "after"));
}

#[test]
fn text_after_the_fence_is_yielded() {
    let lines = kept("```\nx\n```\none\ntwo");
    assert!(has(&lines, "one"));
    assert!(has(&lines, "two"));
}

#[test]
fn two_fences_in_a_row() {
    let lines = kept("```\na\n```\nmid\n~~~\nb\n~~~\nend");
    assert!(has(&lines, "mid"));
    assert!(has(&lines, "end"));
    assert!(!has(&lines, "a"));
    assert!(!has(&lines, "b"));
}
