use crate::{Result, VERSION};

const TOPICS: [(&str, &str); 13] = [
    ("rules", include_str!("docs/rules.md")),
    ("records", include_str!("docs/records.md")),
    ("setup-demo", include_str!("docs/setup-demo.md")),
    ("comment-pass", include_str!("docs/comment-pass.md")),
    ("arch-map", include_str!("docs/arch-map.md")),
    ("planning", include_str!("docs/planning.md")),
    ("plan-to-spec", include_str!("docs/plan-to-spec.md")),
    ("lane", include_str!("docs/lane.md")),
    ("brief-builder", include_str!("docs/brief-builder.md")),
    ("brief-tester", include_str!("docs/brief-tester.md")),
    ("hardening", include_str!("docs/hardening.md")),
    ("design", include_str!("docs/design.md")),
    ("traps", include_str!("docs/traps.md")),
];
pub fn known_topic(topic: &str) -> bool {
    TOPICS.iter().any(|(name, _)| *name == topic)
}

pub fn run(args: &[&str]) -> Result<i32> {
    match args {
        [] | ["--list"] => {
            for (name, _) in TOPICS {
                println!("{name}")
            }
        }
        [topic] => {
            let (_, body) = TOPICS
                .iter()
                .find(|(name, _)| name == topic)
                .ok_or_else(|| format!("unknown topic '{topic}'; run agstd docs --list"))?;
            print!("agstd-prompt: {topic} @ {VERSION}\n\n{body}")
        }
        _ => return Err("invalid docs arguments; run agstd --help".into()),
    }
    Ok(0)
}
