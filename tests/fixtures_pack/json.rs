//! JSON helpers for the runner: pointer removal, the RFC 8785 canonical form
//! (integers only, as `tools/mkresult.py`) and the `result_digest` check.

use serde_json::Value;

/// Remove every value `pointer` (RFC 6901, `*` standing for any array index)
/// reaches. A path that does not exist is not an error.
pub fn remove_pointer(doc: &mut Value, pointer: &str) {
    if pointer.is_empty() {
        return;
    }
    let tokens: Vec<String> = pointer
        .split('/')
        .skip(1)
        .map(|t| t.replace("~1", "/").replace("~0", "~"))
        .collect();
    remove_at(doc, &tokens);
}

fn remove_at(v: &mut Value, tokens: &[String]) {
    let Some((first, rest)) = tokens.split_first() else {
        return;
    };
    match v {
        Value::Object(m) => {
            if rest.is_empty() {
                m.remove(first);
            } else if let Some(child) = m.get_mut(first) {
                remove_at(child, rest);
            }
        }
        Value::Array(a) if first == "*" => {
            if rest.is_empty() {
                a.clear();
            } else {
                for child in a.iter_mut() {
                    remove_at(child, rest);
                }
            }
        }
        Value::Array(a) => {
            let Some(i) = index_token(first).filter(|i| *i < a.len()) else {
                return;
            };
            if rest.is_empty() {
                a.remove(i);
            } else {
                remove_at(&mut a[i], rest);
            }
        }
        _ => {}
    }
}

/// RFC 6901 array index: digits only, no leading zero.
fn index_token(t: &str) -> Option<usize> {
    if t.is_empty() || (t.len() > 1 && t.starts_with('0')) || !t.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    t.parse().ok()
}

pub fn strip(mut v: Value, pointers: &[String]) -> Value {
    for p in pointers {
        remove_pointer(&mut v, p);
    }
    v
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// RFC 8785 for the value space of a result: objects (keys sorted by UTF-16
/// code units), arrays, strings, integers, booleans and null. A float is an error.
pub fn canonical(v: &Value) -> Result<String, String> {
    let mut out = String::new();
    write_canonical(&mut out, v)?;
    Ok(out)
}

fn write_canonical(out: &mut String, v: &Value) -> Result<(), String> {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_f64() {
                return Err(format!("floats are not allowed in a result: {n}"));
            }
            out.push_str(&n.to_string());
        }
        Value::String(s) => write_string(out, s),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(out, x)?;
            }
            out.push(']');
        }
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort_by_key(|k| k.encode_utf16().collect::<Vec<u16>>());
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, k);
                out.push(':');
                write_canonical(out, &m[k])?;
            }
            out.push('}');
        }
    }
    Ok(())
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend(((data.len() as u64) * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, c) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ (!a[4] & a[6]);
            let t1 = a[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a = [
                t1.wrapping_add(t2),
                a[0],
                a[1],
                a[2],
                a[3].wrapping_add(t1),
                a[4],
                a[5],
                a[6],
            ];
        }
        for (x, y) in h.iter_mut().zip(a) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// `sha256:<hex>` of the canonical form of `result` without `result_digest`.
pub fn result_digest(result: &Value) -> Result<String, String> {
    let mut body = result.clone();
    if let Value::Object(m) = &mut body {
        m.remove("result_digest");
    }
    Ok(format!(
        "sha256:{}",
        sha256_hex(canonical(&body)?.as_bytes())
    ))
}

/// Check the stored `result_digest` of `result`; the error says what differs.
pub fn check_digest(label: &str, result: &Value) -> Result<(), String> {
    let stored = result
        .get("result_digest")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{label}: no string `result_digest` to check"))?;
    let want = result_digest(result).map_err(|e| format!("{label}: {e}"))?;
    if stored == want {
        Ok(())
    } else {
        Err(format!(
            "{label}: result_digest is {stored} but the canonical form hashes to {want}"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let long = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(
            sha256_hex(long.as_bytes()),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn pointer_star_removes_from_every_element() {
        let mut v = json!({"checks": [{"a": 1, "d": 5}, {"a": 2, "d": 6}], "x": 1});
        remove_pointer(&mut v, "/checks/*/d");
        assert_eq!(v, json!({"checks": [{"a": 1}, {"a": 2}], "x": 1}));
    }

    #[test]
    fn pointer_removes_whole_subtrees_and_ignores_missing_paths() {
        let mut v = json!({"loosening": {"items": [1]}, "environment": {"host": "h", "tool_versions": {"git": "2"}}});
        for p in [
            "/loosening",
            "/environment/host",
            "/environment/tool_versions/git",
            "/nope/*/x",
            "/environment/host/deeper",
        ] {
            remove_pointer(&mut v, p);
        }
        assert_eq!(v, json!({"environment": {"tool_versions": {}}}));
    }

    #[test]
    fn pointer_numeric_index_escapes_and_literal_star_key() {
        let mut v = json!({"a/b": [10, 20, 30], "~k": 1, "o": {"*": 1, "z": 2}});
        remove_pointer(&mut v, "/a~1b/1");
        remove_pointer(&mut v, "/~0k");
        remove_pointer(&mut v, "/o/*");
        assert_eq!(v, json!({"a/b": [10, 30], "o": {"z": 2}}));
        let mut w = json!({"a": [1, 2]});
        remove_pointer(&mut w, "/a/01");
        remove_pointer(&mut w, "/a/9");
        assert_eq!(w, json!({"a": [1, 2]}));
        remove_pointer(&mut w, "/a/*");
        assert_eq!(w, json!({"a": []}));
    }

    #[test]
    fn canonical_matches_mkresult_vector() {
        let doc = json!({
            "b": [1, {"z": null, "a": true}],
            "a": "q\"\\\n\t\u{1}é\u{7f}😀",
            "é": -5,
            "\u{d7ff}": 0,
            "😀": 1,
            "c": {}
        });
        let want = "{\"a\":\"q\\\"\\\\\\n\\t\\u0001é\u{7f}😀\",\"b\":[1,{\"a\":true,\"z\":null}],\"c\":{},\"é\":-5,\"\u{d7ff}\":0,\"😀\":1}";
        assert_eq!(canonical(&doc).unwrap(), want);
        assert_eq!(
            result_digest(&doc).unwrap(),
            "sha256:41e1e96ff77ac5c142467d0f5cf98f4cc4316ecfe443dda78bbe64f0b9866150"
        );
    }

    #[test]
    fn canonical_sorts_keys_by_utf16_code_units() {
        let doc = json!({"\u{ff5e}": 1, "\u{1f600}": 2});
        assert_eq!(canonical(&doc).unwrap(), "{\"\u{1f600}\":2,\"\u{ff5e}\":1}");
    }

    #[test]
    fn canonical_escapes_control_characters_lowercase() {
        let doc = json!("\u{8}\u{c}\r\u{1f}\u{1b}");
        assert_eq!(canonical(&doc).unwrap(), "\"\\b\\f\\r\\u001f\\u001b\"");
    }

    #[test]
    fn canonical_rejects_floats() {
        assert!(canonical(&json!({"x": 1.5})).is_err());
        assert!(canonical(&json!({"x": 1.0})).is_err());
    }

    #[test]
    fn digest_ignores_the_stored_key_and_detects_tampering() {
        let mut doc = json!({"status": "pass", "n": 3});
        let d = result_digest(&doc).unwrap();
        doc["result_digest"] = json!(d);
        assert!(check_digest("t", &doc).is_ok());
        doc["n"] = json!(4);
        assert!(check_digest("t", &doc).unwrap_err().contains("hashes to"));
        assert!(check_digest("t", &json!({})).is_err());
    }
}
