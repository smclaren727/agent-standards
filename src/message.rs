use crate::{Result, check::outside, pattern};

pub struct Message<'a> {
    pub subject: &'a str,
    pub header: &'a str,
    pub kind: Option<&'a str>,
    pub breaking: bool,
    merge: bool,
}
pub fn parse_title(header: &str) -> Option<(&str, bool)> {
    let captures=pattern!(r"^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([A-Za-z0-9._/-]+\))?(!)?: (\S.*)$").captures(header)?;
    Some((captures.get(1)?.as_str(), captures.get(3).is_some()))
}

pub fn parse(text: &str) -> Message<'_> {
    let mut lines = text.lines().skip_while(|l| l.trim().is_empty());
    let subject = lines.next().unwrap_or_default();
    let body: Vec<_> = lines
        .skip_while(|l| !l.trim().is_empty())
        .skip_while(|l| l.trim().is_empty())
        .collect();
    let merge = [
        "Merge pull request #",
        "Merge branch '",
        "Merge tag '",
        "Merge remote-tracking branch '",
    ]
    .iter()
    .any(|s| subject.starts_with(s));
    let header = if merge {
        body.first().copied().unwrap_or_default()
    } else {
        subject
    };
    let title = parse_title(header);
    let kind = if pattern!(r#"^Revert ".+"$"#).is_match(header) {
        Some("revert")
    } else {
        title.map(|(kind, _)| kind)
    };
    let breaking = title.is_some_and(|(_, breaking)| breaking)
        || outside(body.into_iter()).any(|l| pattern!(r"^BREAKING[ -]CHANGE: \S").is_match(l));
    Message {
        subject,
        header,
        kind,
        breaking,
        merge,
    }
}
impl Message<'_> {
    fn failure(&self) -> Option<String> {
        if self.subject.is_empty() {
            return Some("commit message is empty".into());
        }
        if self.kind.is_some()
            || ["fixup! ", "amend! ", "squash! "]
                .iter()
                .any(|s| self.subject.starts_with(s))
        {
            return None;
        }
        if self.merge {
            return Some(format!(
                "merge commit has no Conventional Commit header on its first body line: {}",
                self.subject
            ));
        }
        Some(format!(
            "commit header is not '<type>[(scope)][!]: <description>': {}",
            self.subject
        ))
    }
}
pub fn hook(text: &str) -> Result<i32> {
    let kept = text
        .lines()
        .take_while(|l| *l != "# ------------------------ >8 ------------------------")
        .collect::<Vec<_>>();
    let stripped = kept
        .iter()
        .copied()
        .filter(|l| !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let kept = kept.join("\n");
    let first = parse(&stripped);
    if let Some(reason) = first.failure() {
        eprintln!("fail: {reason}");
        return Ok(1);
    }
    let second = parse(&kept);
    if second.failure().is_some() || second.header != first.header {
        eprintln!(
            "fail: commit message reads differently with its # lines kept; put the header before any # line"
        );
        return Ok(1);
    }
    Ok(0)
}

#[cfg(test)]
mod tests;
