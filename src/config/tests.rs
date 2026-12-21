use super::*;

fn matches(glob_text: &str, path: &str) -> bool {
    compile(glob_text).unwrap().is_match(path)
}

#[test]
fn glob_accepts_plain_patterns() {
    for text in [
        "*",
        "**",
        "src/*.rs",
        "tests/**",
        "**/x.md",
        "a/**/b",
        "AGENTS.md",
        ".github/**",
        "a?c",
    ] {
        assert!(glob(text).is_ok(), "{text}");
    }
}

#[test]
fn glob_rejects_leading_slash() {
    assert!(glob("/src").is_err());
    assert!(glob("/").is_err());
}

#[test]
fn glob_rejects_dot_dot_segment() {
    for text in ["..", "../x", "a/../b", "a/.."] {
        assert!(glob(text).is_err(), "{text}");
    }
}

#[test]
fn glob_allows_dots_that_are_not_a_dot_dot_segment() {
    assert!(glob("a..b").is_ok());
    assert!(glob("...").is_ok());
}

#[test]
fn glob_rejects_negation() {
    assert!(glob("!src").is_err());
    assert!(glob("a/!b").is_err());
}

#[test]
fn glob_rejects_braces() {
    assert!(glob("{a,b}").is_err());
    assert!(glob("a{").is_err());
}

#[test]
fn glob_rejects_brackets() {
    assert!(glob("[ab]").is_err());
    assert!(glob("a[").is_err());
}

#[test]
fn glob_rejects_empty() {
    assert!(glob("").is_err());
}

#[test]
fn star_matches_within_one_segment() {
    assert!(matches("*.md", "README.md"));
    assert!(matches("src/*.rs", "src/main.rs"));
    assert!(matches("a*c", "abc"));
    assert!(matches("a*c", "ac"));
}

#[test]
fn star_does_not_cross_slash() {
    assert!(!matches("*.md", "docs/README.md"));
    assert!(!matches("src/*.rs", "src/a/main.rs"));
    assert!(!matches("a*c", "a/c"));
}

#[test]
fn match_is_anchored() {
    assert!(!matches("*.md", "README.md.bak"));
    assert!(!matches("*.md", "xREADME.txt"));
    assert!(!matches("src", "xsrc"));
    assert!(!matches("src", "src/a"));
}

#[test]
fn question_mark_matches_one_non_slash_char() {
    assert!(matches("a?c", "abc"));
    assert!(!matches("a?c", "ac"));
    assert!(!matches("a?c", "abbc"));
    assert!(!matches("a?c", "a/c"));
}

#[test]
fn double_star_at_end_matches_zero_or_more_segments() {
    assert!(matches("tests/**", "tests/a"));
    assert!(matches("tests/**", "tests/a/b/c.rs"));
    assert!(!matches("tests/**", "tests"));
    assert!(!matches("tests/**", "other/a"));
    assert!(!matches("tests/**", "xtests/a"));
}

#[test]
fn double_star_at_start_matches_zero_or_more_segments() {
    assert!(matches("**/x.md", "x.md"));
    assert!(matches("**/x.md", "a/x.md"));
    assert!(matches("**/x.md", "a/b/x.md"));
    assert!(!matches("**/x.md", "a/y.md"));
    assert!(!matches("**/x.md", "ax.md"));
}

#[test]
fn double_star_in_the_middle_matches_zero_or_more_segments() {
    assert!(matches("a/**/b", "a/b"));
    assert!(matches("a/**/b", "a/x/b"));
    assert!(matches("a/**/b", "a/x/y/b"));
    assert!(!matches("a/**/b", "ab"));
    assert!(!matches("a/**/b", "a/x/c"));
    assert!(!matches("a/**/b", "x/a/b"));
}

#[test]
fn lone_double_star_matches_everything() {
    assert!(matches("**", "a"));
    assert!(matches("**", "a/b/c"));
    assert!(matches("**", ".hidden/x"));
}

#[test]
fn dotfiles_match_star_and_double_star() {
    assert!(matches("*", ".gitignore"));
    assert!(matches("**", ".github/workflows/ci.yml"));
    assert!(matches("src/*", "src/.hidden"));
    assert!(matches("**/*.yml", ".github/workflows/ci.yml"));
    assert!(matches("a/**/b", "a/.x/b"));
}

#[test]
fn dots_are_literal() {
    assert!(matches("a.b", "a.b"));
    assert!(!matches("a.b", "axb"));
    assert!(matches("*.md", "x.md"));
    assert!(!matches("*.md", "xmd"));
}

#[test]
fn regex_metacharacters_are_literal() {
    assert!(matches("a+b", "a+b"));
    assert!(!matches("a+b", "aab"));
    assert!(matches("a(b)", "a(b)"));
    assert!(!matches("a(b)", "ab"));
    assert!(matches("a$", "a$"));
    assert!(!matches("a$", "a"));
    assert!(matches("a|b", "a|b"));
    assert!(!matches("a|b", "a"));
    assert!(matches("a^b", "a^b"));
}

#[test]
fn exact_path_matches_only_itself() {
    assert!(matches("AGENTS.md", "AGENTS.md"));
    assert!(!matches("AGENTS.md", "docs/AGENTS.md"));
    assert!(!matches("AGENTS.md", "agents.md"));
    assert!(matches("docs/specs/a.md", "docs/specs/a.md"));
    assert!(!matches("docs/specs/a.md", "docs/specs"));
}
