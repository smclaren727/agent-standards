use super::*;

pub(super) fn result_digest(result: &Value) -> Result<String> {
    fn encode(v: &Value, out: &mut Vec<u8>) -> Result<()> {
        match v {
            Value::Object(map) => {
                let mut keys: Vec<_> = map.keys().collect();
                keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
                out.push(b'{');
                for (i, key) in keys.into_iter().enumerate() {
                    if i > 0 {
                        out.push(b',')
                    }
                    serde_json::to_writer(&mut *out, key).unwrap();
                    out.push(b':');
                    encode(&map[key], out)?;
                }
                out.push(b'}');
            }
            Value::Array(items) => {
                out.push(b'[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(b',')
                    }
                    encode(item, out)?;
                }
                out.push(b']');
            }
            Value::Number(n) if n.is_f64() => return Err("expected integer in result".into()),
            _ => serde_json::to_writer(out, v).unwrap(),
        }
        Ok(())
    }
    let mut bytes = Vec::new();
    encode(result, &mut bytes)?;
    Ok(digest(&bytes))
}

pub(super) fn check(file: &str, opts: &Options) -> Result<i32> {
    let mut r: Value = serde_json::from_slice(&fs::read(file).map_err(|e| e.to_string())?)
        .map_err(|_| "invalid result JSON")?;
    let stored = r
        .as_object_mut()
        .and_then(|o| o.remove("result_digest"))
        .ok_or("missing result digest")?;
    if stored != result_digest(&r)? {
        return Err("wrong result digest".into());
    }
    if valid(&r, opts.offline).is_none() {
        return Err("malformed or contradictory verification result".into());
    }
    if r["status"] != "pass" {
        println!("check-result: not a full pass");
        return Ok(1);
    }
    if !opts.offline && !matches_checkout(&r, opts) {
        println!("check-result: result differs from checkout");
        return Ok(1);
    }
    println!("check-result: ok");
    Ok(0)
}

fn matches_checkout(r: &Value, opts: &Options) -> bool {
    let mut live = json!({});
    if r["agstd_version"] != VERSION
        || inspect(opts, &mut live, None, &mut lane::Reasons::default()) != Ok("pass")
        || live["coverage_claim"] != r["coverage_claim"]
        || live["candidate"] != r["candidate"]
        || live["test_first_evidence"] != r["test_first_evidence"]
    {
        return false;
    }
    let expected = live["checks"].as_array().unwrap();
    let saved = r["checks"].as_array().unwrap();
    expected.len() == saved.len()
        && expected.iter().zip(saved).all(|(a, b)| {
            ["name", "group", "kind", "host"]
                .iter()
                .all(|&k| a[k] == b[k])
        })
}

fn recorded_pin<'a>(r: &'a Value, prompts: &[&'a str]) -> Option<&'a str> {
    let (c, inventory) = (&r["candidate"], &r["loosening"]);
    let version = r["agstd_version"].as_str()?;
    if c["base_sha"].is_null()
        || c["base_sha"] == c["sha"]
        || c["range_commits"] == 0
        || r["coverage_claim"] == "docs_only"
    {
        return None;
    }
    let well_formed = |v: &str| {
        crate::pattern!(r"^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$").is_match(v)
    };
    if inventory.is_null() {
        return prompts
            .iter()
            .copied()
            .find(|v| *v != version && well_formed(v));
    }
    if inventory["base"] != c["base_sha"] {
        return None;
    }
    let item = inventory["items"]
        .as_array()?
        .iter()
        .find(|i| i["path"] == crate::PIN)?;
    let (old, new) = item["summary"]
        .as_str()?
        .strip_prefix("pin ")?
        .split_once(" -> ")?;
    (new == version && well_formed(old)).then_some(old)
}
fn valid(r: &Value, offline: bool) -> Option<()> {
    let version = r["agstd_version"].as_str()?;
    let status = r["status"].as_str()?;
    let env = &r["environment"];
    env["host"].as_str()?;
    env["tool_versions"]["git"].as_str()?;
    env["outside_inputs"]
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<Vec<_>>>()?;
    r["exceptions"].as_array()?;
    let checks = r["checks"].as_array()?;
    let docs = r["coverage_claim"] == "docs_only";
    let skipped = checks.iter().any(|c| c["status"] == "skipped");
    let expected_claim = if status == "pass" && (docs || skipped) {
        "docs_only"
    } else {
        coverage(status)
    };
    if r["schema"] != SCHEMA
        || env["hooks"]["proves_hooks_ran"] != false
        || r.get("agstd_build").is_some_and(|v| !v.is_string())
        || r["coverage_claim"] != expected_claim
        || (docs || skipped)
            && checks
                .iter()
                .any(|c| (c["group"] == "full") != (c["status"] == "skipped"))
    {
        return None;
    }
    let prompts = r["prompts_used"]
        .as_array()?
        .iter()
        .map(|p| Some(prompt(p.as_str()?)?.1))
        .collect::<Option<Vec<_>>>()?;
    let candidate = r.get("candidate")?;
    let headers = r.get("commit_headers")?;
    let evidence = r.get("test_first_evidence")?;
    let inventory = r.get("loosening")?;
    let error = r.get("error")?;
    if !error.is_null() {
        error["message"].as_str()?;
        return (matches!(
            error["code"].as_str()?,
            "not_a_repo"
                | "unmerged"
                | "no_commits"
                | "pin"
                | "config"
                | "base"
                | "history"
                | "evidence"
        ) && status == "incomplete"
            && checks.is_empty()
            && candidate.is_null()
            && headers.is_null()
            && inventory.is_null()
            && evidence.is_null())
        .then_some(());
    }
    if !inventory.is_null()
        && (inventory["schema"] != "agstd-loosening/v1" || !inventory["items"].is_array())
    {
        return None;
    }
    let c = candidate;
    let width = c["sha"].as_str()?.len();
    let oid = |v: &Value| {
        v.as_str()
            .is_some_and(|s| s.len() == width && s.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    let base = c.get("base_sha")?;
    let merge = c.get("merge_base_sha")?;
    let ancestor = c.get("base_is_ancestor")?;
    if !KINDS.contains(&c["kind"].as_str()?)
        || !matches!(width, 40 | 64)
        || !oid(&c["sha"])
        || !oid(&c["tree"])
        || !crate::pattern!(r"^sha256:[0-9a-f]{64}$").is_match(c["config_digest"].as_str()?)
        || !matches!(c.get("pr_title")?, Value::Null | Value::String(_))
    {
        return None;
    }
    if base.is_null() {
        if !merge.is_null() || !ancestor.is_null() || c["kind"] != "root_commit" {
            return None;
        }
    } else if !oid(base)
        || ancestor.as_bool()? != (merge == base)
        || !(merge.is_null() || oid(merge))
    {
        return None;
    }
    if docs
        && (base.is_null()
            || base == &c["sha"]
            || c["range_commits"] == 0
            || inventory["items"].as_array().is_some_and(|items| {
                items.iter().any(|item| {
                    item["category"] == "test_change"
                        || !item["path"].as_str().is_some_and(|p| p.ends_with(".md"))
                        || item["old_path"]
                            .as_str()
                            .is_some_and(|p| !p.ends_with(".md"))
                })
            }))
    {
        return None;
    }
    let checkout = base
        .as_str()
        .filter(|_| !offline)
        .and_then(|b| View::tree(Path::new("."), b).ok());
    let base_unread = checkout.is_none();
    let pin = match checkout {
        Some(view) => view.pin(false).ok(),
        None => recorded_pin(r, &prompts).map(str::to_owned),
    };
    let unsettled = base_unread
        && prompts
            .iter()
            .any(|&rev| rev != version && Some(rev) == pin.as_deref());
    let prompts_ok = prompts
        .into_iter()
        .all(|rev| rev == version || Some(rev) == pin.as_deref());
    let header_ok = header_status(headers, c)?;
    let lane_ok = lane::consistent(evidence, base.as_str(), version, pin.as_deref()).ok()?;
    if ancestor == false {
        return (checks.is_empty() && status == "fail").then_some(());
    }
    let lane_status = if evidence["mode"] == "undeclared" {
        "incomplete"
    } else if lane_ok {
        "pass"
    } else {
        "fail"
    };
    let mut parts = vec![lane_status, if header_ok { "pass" } else { "fail" }];
    if !prompts_ok {
        parts.push("fail");
    }
    if checks.len() < 3
        || checks[0]["name"] != "core"
        || checks[checks.len() - 2]["name"] != "suite_presence"
        || checks[checks.len() - 1]["name"] != "acceptance_presence"
    {
        return None;
    }
    for (i, entry) in checks.iter().enumerate() {
        let presence = i >= checks.len() - 2;
        if (i == 0 || presence)
            && (entry["group"] != "static" || entry["kind"] != "check" || entry["host"] != "any")
        {
            return None;
        }
        if presence
            && (!entry["exit_code"].is_null()
                || !entry["confinement"].is_null()
                || !matches!(entry["status"].as_str()?, "pass" | "incomplete"))
        {
            return None;
        }
        if i == 0
            && (entry["confinement"] != "unconfined"
                || !matches!(entry["exit_code"].as_i64()?, 0 | 1))
        {
            return None;
        }
        parts.push(check_status(entry, presence)?);
    }
    let expected = worst(parts.into_iter());
    (status == expected
        || status == "fail"
            && matches!(expected, "pass" | "pending")
            && (unsettled || evidence["spec_sha"].is_string()))
    .then_some(())
}

fn header_status(h: &Value, c: &Value) -> Option<bool> {
    let commits = h["commits"].as_array()?;
    if c["range_commits"].as_u64()? != commits.len() as u64 {
        return None;
    }
    let mut valid = true;
    let mut breaking = false;
    for row in commits {
        row["sha"].as_str()?;
        row["header"].as_str()?;
        valid &= row["valid"].as_bool()?;
        breaking |= row["breaking"].as_bool()?;
    }
    let title = h.get("pr_title_valid")?;
    let preserved = h.get("breaking_preserved")?;
    if let Some(text) = c["pr_title"].as_str() {
        let parsed = message::parse_title(text);
        let keeps_mark = !breaking || parsed.is_some_and(|(_, b)| b);
        if (!title.is_null() || !preserved.is_null())
            && (title.as_bool()? != parsed.is_some() || preserved.as_bool()? != keeps_mark)
        {
            return None;
        }
        valid &= parsed.is_some();
        return (valid == h["valid"].as_bool()?).then_some(valid && keeps_mark);
    } else if !title.is_null() || !preserved.is_null() {
        return None;
    }
    (valid == h["valid"].as_bool()?).then_some(valid)
}

fn check_status(entry: &Value, presence: bool) -> Option<&str> {
    entry["name"].as_str()?;
    entry["host"].as_str()?;
    entry["duration_ms"].as_u64()?;
    let status = entry["status"].as_str()?;
    let exit = entry.get("exit_code")?;
    let report = entry.get("suite_report")?;
    let kind = entry["kind"].as_str()?;
    if !matches!(entry["group"].as_str()?, "static" | "full")
        || !matches!(kind, "check" | "suite" | "acceptance")
        || !matches!(entry.get("error")?, Value::Null | Value::String(_))
        || !matches!(entry.get("confinement")?, Value::Null | Value::String(_))
        || !(exit.is_null() || exit.is_i64())
    {
        return None;
    }
    if status == "skipped" {
        return (entry["group"] == "full"
            && entry["skip_reason"] == "docs_only"
            && entry["duration_ms"] == 0
            && exit.is_null()
            && report.is_null()
            && entry["error"].is_null()
            && entry["confinement"].is_null())
        .then_some("pass");
    }
    if entry.get("skip_reason").is_some() {
        return None;
    }
    if kind == "suite" && status == "pass" && report.is_null() {
        return None;
    }
    if !report.is_null()
        && (kind != "suite" || checks::suite_status(report, exit.as_i64()?) != status)
    {
        return None;
    }
    match status {
        "pass" if entry["error"].is_null() && if presence { exit.is_null() } else { exit == 0 } => {
            Some(status)
        }
        "pending"
            if exit.is_null() && entry["confinement"].is_null() && entry["error"].is_string() =>
        {
            Some(status)
        }
        "incomplete" if exit.is_null() || kind == "suite" && exit == 0 => Some(status),
        "fail" if exit != 0 || kind == "suite" && !report.is_null() => Some(status),
        _ => None,
    }
}
