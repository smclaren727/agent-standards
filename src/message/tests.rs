use super::*;

const TYPES: [&str; 11] = [
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

fn hook_code(text: &str) -> i32 {
    hook(text).unwrap()
}

#[test]
fn title_accepts_every_type() {
    for ty in TYPES {
        let header = format!("{ty}: x");
        assert_eq!(parse_title(&header), Some((ty, false)), "{header}");
    }
}

#[test]
fn title_accepts_every_type_with_scope_and_bang() {
    for ty in TYPES {
        let header = format!("{ty}(core)!: x");
        assert_eq!(parse_title(&header), Some((ty, true)), "{header}");
    }
}

#[test]
fn title_rejects_unknown_types() {
    for header in ["feature: x", "wip: x", "Revert: x", "release: x", ": x"] {
        assert_eq!(parse_title(header), None, "{header}");
    }
}

#[test]
fn title_rejects_uppercase_type() {
    assert_eq!(parse_title("Feat: x"), None);
    assert_eq!(parse_title("FIX: x"), None);
}

#[test]
fn title_scope_characters() {
    assert_eq!(parse_title("feat(a.b_c/d-E9): x"), Some(("feat", false)));
    assert_eq!(parse_title("fix(0): x"), Some(("fix", false)));
}

#[test]
fn title_rejects_bad_scopes() {
    for header in [
        "feat(): x",
        "feat(a b): x",
        "feat(a:b): x",
        "feat(a)(b): x",
        "feat(a: x",
        "feat(a)): x",
        "feat(é): x",
    ] {
        assert_eq!(parse_title(header), None, "{header}");
    }
}

#[test]
fn title_bang_reports_breaking() {
    assert_eq!(parse_title("feat!: x"), Some(("feat", true)));
    assert_eq!(parse_title("feat(a)!: x"), Some(("feat", true)));
    assert_eq!(parse_title("feat: x!"), Some(("feat", false)));
}

#[test]
fn title_rejects_misplaced_bang() {
    assert_eq!(parse_title("feat!(a): x"), None);
    assert_eq!(parse_title("feat!!: x"), None);
}

#[test]
fn title_requires_one_space_after_colon() {
    assert_eq!(parse_title("feat:x"), None);
    assert_eq!(parse_title("feat:  x"), None);
    assert_eq!(parse_title("feat:\tx"), None);
    assert_eq!(parse_title("feat : x"), None);
}

#[test]
fn title_requires_a_description() {
    assert_eq!(parse_title("feat:"), None);
    assert_eq!(parse_title("feat: "), None);
    assert_eq!(parse_title("feat:  "), None);
}

#[test]
fn title_allows_trailing_space_and_colons_in_description() {
    assert_eq!(parse_title("feat: x  "), Some(("feat", false)));
    assert_eq!(parse_title("feat: a: b"), Some(("feat", false)));
}

#[test]
fn title_rejects_non_headers() {
    for header in [
        "",
        "WIP",
        "Merge branch 'x'",
        "Revert \"feat: x\"",
        "fixup! feat: x",
    ] {
        assert_eq!(parse_title(header), None, "{header:?}");
    }
}

#[test]
fn parse_plain_header() {
    let m = parse("feat: add x\n");
    assert_eq!(m.subject, "feat: add x");
    assert_eq!(m.header, "feat: add x");
    assert_eq!(m.kind, Some("feat"));
    assert!(!m.breaking);
}

#[test]
fn parse_bang_is_breaking() {
    let m = parse("refactor(core)!: rename\n");
    assert_eq!(m.kind, Some("refactor"));
    assert!(m.breaking);
}

#[test]
fn parse_unparsed_subject_has_no_kind() {
    for text in ["WIP\n", "feature: x\n", "Feat: x\n", "feat:x\n"] {
        let m = parse(text);
        assert_eq!(m.kind, None, "{text:?}");
        assert!(!m.breaking, "{text:?}");
    }
}

#[test]
fn parse_drops_leading_and_trailing_blank_lines() {
    let m = parse("\n\nfeat: x\n\n\n");
    assert_eq!(m.subject, "feat: x");
    assert_eq!(m.kind, Some("feat"));
}

#[test]
fn parse_converts_crlf() {
    let m = parse("fix: x\r\n\r\nBREAKING CHANGE: y\r\n");
    assert_eq!(m.subject, "fix: x");
    assert_eq!(m.kind, Some("fix"));
    assert!(m.breaking);
}

#[test]
fn parse_keeps_hash_lines() {
    let m = parse("# note\nfeat: x\n");
    assert_eq!(m.subject, "# note");
    assert_eq!(m.kind, None);
}

#[test]
fn parse_does_not_apply_scissors() {
    let text =
        "feat: x\n\n# ------------------------ >8 ------------------------\nBREAKING CHANGE: y\n";
    assert!(parse(text).breaking);
}

#[test]
fn parse_merge_wrapper_uses_first_body_line() {
    for subject in [
        "Merge pull request #12 from org/feat-x",
        "Merge branch 'x'",
        "Merge tag 'v1'",
        "Merge remote-tracking branch 'origin/x'",
    ] {
        let text = format!("{subject}\n\nfeat(api): add endpoint\n");
        let m = parse(&text);
        assert_eq!(m.subject, subject);
        assert_eq!(m.header, "feat(api): add endpoint", "{subject}");
        assert_eq!(m.kind, Some("feat"), "{subject}");
        assert!(!m.breaking, "{subject}");
    }
}

#[test]
fn parse_merge_wrapper_skips_blank_lines_before_header() {
    let m = parse("Merge branch 'x'\n\n\n\nfix: y\n");
    assert_eq!(m.header, "fix: y");
    assert_eq!(m.kind, Some("fix"));
}

#[test]
fn parse_merge_wrapper_with_bang_header_is_breaking() {
    let m = parse("Merge branch 'x'\n\nfeat!: drop\n");
    assert_eq!(m.kind, Some("feat"));
    assert!(m.breaking);
}

#[test]
fn parse_merge_wrapper_with_prose_body_has_no_kind() {
    let m = parse("Merge branch 'x' into main\n\nsome text\n");
    assert_eq!(m.kind, None);
}

#[test]
fn parse_merge_wrapper_without_body_has_no_kind() {
    assert_eq!(parse("Merge branch 'x'\n").kind, None);
}

#[test]
fn parse_non_wrapper_merge_subject_is_not_a_wrapper() {
    let m = parse("Merge stuff\n\nfeat: x\n");
    assert_eq!(m.header, "Merge stuff");
    assert_eq!(m.kind, None);
}

#[test]
fn parse_footer_with_space_and_hyphen() {
    assert!(parse("feat: x\n\nBREAKING CHANGE: removes y\n").breaking);
    assert!(parse("fix: x\n\nBREAKING-CHANGE: y\n").breaking);
}

#[test]
fn parse_footer_in_middle_of_body() {
    assert!(parse("feat: x\n\nSome text.\nBREAKING CHANGE: real\nMore text.\n").breaking);
}

#[test]
fn parse_footer_on_revert_subject() {
    assert!(parse("Revert \"feat: add x\"\n\nBREAKING CHANGE: x is gone again\n").breaking);
}

#[test]
fn parse_footer_indented_is_not_breaking() {
    assert!(!parse("feat: x\n\n  BREAKING CHANGE: indented\n").breaking);
    assert!(!parse("feat: x\n\n\tBREAKING CHANGE: indented\n").breaking);
}

#[test]
fn parse_footer_in_backtick_fence_is_not_breaking() {
    assert!(!parse("feat: x\n\n```\nBREAKING CHANGE: example\n```\n").breaking);
}

#[test]
fn parse_footer_in_tilde_fence_is_not_breaking() {
    assert!(!parse("feat: x\n\n~~~~\nBREAKING CHANGE: example\n~~~~\n").breaking);
}

#[test]
fn parse_footer_after_closed_fence_is_breaking() {
    assert!(parse("feat: x\n\n```\ncode\n```\nBREAKING CHANGE: y\n").breaking);
}

#[test]
fn parse_footer_in_block_quote_is_not_breaking() {
    assert!(!parse("feat: x\n\n> BREAKING CHANGE: quoted\n").breaking);
    assert!(!parse("feat: x\n\n   > BREAKING CHANGE: quoted\n").breaking);
}

#[test]
fn parse_footer_needs_a_trailing_non_space() {
    assert!(!parse("feat: x\n\nBREAKING CHANGE: \n").breaking);
    assert!(!parse("feat: x\n\nBREAKING CHANGE:\n").breaking);
    assert!(!parse("feat: x\n\nBREAKING CHANGE:  \n").breaking);
}

#[test]
fn parse_footer_is_case_sensitive() {
    assert!(!parse("feat: x\n\nbreaking change: y\n").breaking);
    assert!(!parse("feat: x\n\nBreaking Change: y\n").breaking);
}

#[test]
fn parse_footer_directly_after_header_is_not_in_body() {
    assert!(!parse("feat: x\nBREAKING CHANGE: no blank line\n").breaking);
}

#[test]
fn hook_accepts_every_type() {
    for ty in TYPES {
        assert_eq!(hook_code(&format!("{ty}: x\n")), 0, "{ty}");
    }
}

#[test]
fn hook_accepts_scope_and_bang() {
    assert_eq!(hook_code("fix(parser): handle y\n"), 0);
    assert_eq!(hook_code("feat(a.b_c/d-E9): x\n"), 0);
    assert_eq!(hook_code("feat!: drop z\n"), 0);
    assert_eq!(hook_code("refactor(core)!: rename\n"), 0);
}

#[test]
fn hook_rejects_malformed_headers() {
    for text in [
        "feature: x\n",
        "feat:x\n",
        "feat:  x\n",
        "feat:\tx\n",
        "Feat: x\n",
        "feat(): x\n",
        "feat(a b): x\n",
        "feat: \n",
        "WIP\n",
    ] {
        assert_eq!(hook_code(text), 1, "{text:?}");
    }
}

#[test]
fn hook_allows_trailing_space() {
    assert_eq!(hook_code("feat: x  \n"), 0);
}

#[test]
fn hook_rejects_empty_messages() {
    for text in [
        "",
        "\n",
        "\n\n  \n",
        "# comment\n# more\n",
        "# ------------------------ >8 ------------------------\nfeat: x\n",
    ] {
        assert_eq!(hook_code(text), 1, "{text:?}");
    }
}

#[test]
fn hook_ignores_leading_blank_lines() {
    assert_eq!(hook_code("\n\nfeat: x\n"), 0);
}

#[test]
fn hook_accepts_crlf() {
    assert_eq!(hook_code("feat: x\r\n\r\nbody\r\n"), 0);
    assert_eq!(hook_code("fix: x\r\n\r\nBREAKING CHANGE: y\r\n"), 0);
    assert_eq!(hook_code("feat:x\r\n"), 1);
}

#[test]
fn hook_drops_everything_from_the_scissors_line() {
    let text = "feat: x\n\nbody\n# ------------------------ >8 ------------------------\n# Do not modify or remove the line above.\ndiff --git a/x b/x\n";
    assert_eq!(hook_code(text), 0);
}

#[test]
fn hook_scissors_ahead_of_header_leaves_nothing() {
    let text = "# ------------------------ >8 ------------------------\nfeat: x\n";
    assert_eq!(hook_code(text), 1);
}

#[test]
fn hook_refuses_hash_line_before_header() {
    assert_eq!(hook_code("# note\nfeat: x\n"), 1);
}

#[test]
fn hook_accepts_hash_lines_after_header() {
    assert_eq!(
        hook_code("feat: x\n\n# Please enter the commit message\n# more\n"),
        0
    );
    assert_eq!(hook_code("feat: x\n# comment\n"), 0);
}

#[test]
fn hook_accepts_git_revert_subject() {
    assert_eq!(
        hook_code("Revert \"feat: add x\"\n\nThis reverts commit 0123456789abcdef.\n"),
        0
    );
    assert_eq!(
        hook_code("Revert \"feat: add x\"\n\nBREAKING CHANGE: gone\n"),
        0
    );
}

#[test]
fn hook_rejects_unquoted_revert() {
    assert_eq!(hook_code("Revert feat: x\n"), 1);
    assert_eq!(hook_code("Revert \"\"\n"), 1);
}

#[test]
fn hook_accepts_autosquash_forms() {
    for text in ["fixup! feat: x\n", "squash! feat: x\n", "amend! feat: x\n"] {
        assert_eq!(hook_code(text), 0, "{text:?}");
    }
}

#[test]
fn hook_accepts_merge_wrappers_with_header_body_line() {
    for text in [
        "Merge pull request #12 from org/feat-x\n\nfeat(api): add endpoint\n",
        "Merge branch 'x'\n\nfeat!: drop\n",
        "Merge tag 'v1'\n\nchore: bump\n",
        "Merge remote-tracking branch 'origin/x'\n\nfix: y\n",
        "Merge branch 'r'\n\nRevert \"feat: x\"\n",
    ] {
        assert_eq!(hook_code(text), 0, "{text:?}");
    }
}

#[test]
fn hook_rejects_merge_wrappers_without_header_body_line() {
    for text in [
        "Merge pull request #12 from org/feat-x\n",
        "Merge branch 'x'\n",
        "Merge tag 'v1'\n",
        "Merge remote-tracking branch 'origin/x'\n",
        "Merge branch 'x' into main\n\nsome text\n",
        "Merge stuff\n",
    ] {
        assert_eq!(hook_code(text), 1, "{text:?}");
    }
}

#[test]
fn hook_refuses_hash_line_ahead_of_merge_body_header() {
    assert_eq!(
        hook_code("Merge branch 'x'\n\n# Conflicts:\n#\tsrc/a.txt\nfeat: x\n"),
        1
    );
}

#[test]
fn hook_accepts_hash_lines_after_merge_body_header() {
    assert_eq!(
        hook_code("Merge branch 'x'\n\nfeat: x\n# Conflicts:\n#\tsrc/a.txt\n"),
        0
    );
}
