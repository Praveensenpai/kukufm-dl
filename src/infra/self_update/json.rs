//! Minimal zero-dependency JSON helpers for GitHub release and update-state payloads.

pub(super) fn extract_json_string(raw: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let after_key = raw.find(&needle)? + needle.len();
    let rest = raw[after_key..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let mut chars = rest.strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == '"' {
            return Some(out);
        }
        if c == '\\' {
            out.push(chars.next()?);
        } else {
            out.push(c);
        }
    }
    None
}

pub(super) fn extract_json_u64(raw: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let after_key = raw.find(&needle)? + needle.len();
    let rest = raw[after_key..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u64>().ok()
}

pub(super) fn extract_json_bool(raw: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\"");
    let after_key = raw.find(&needle)? + needle.len();
    let rest = raw[after_key..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub(super) fn extract_assets(raw: &str) -> Vec<(String, String)> {
    let Some(pos) = raw.find("\"assets\"") else {
        return Vec::new();
    };
    let Some(arr_start) = raw[pos..].find('[') else {
        return Vec::new();
    };
    let slice = &raw[pos + arr_start + 1..];
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut obj_start = None;
    for (idx, ch) in slice.char_indices() {
        if ch == ']' && depth == 0 {
            break;
        }
        step_asset_scan(slice, idx, ch, &mut depth, &mut obj_start, &mut out);
    }
    out
}

fn step_asset_scan(
    slice: &str,
    idx: usize,
    ch: char,
    depth: &mut usize,
    obj_start: &mut Option<usize>,
    out: &mut Vec<(String, String)>,
) {
    match ch {
        '{' => {
            if *depth == 0 {
                *obj_start = Some(idx);
            }
            *depth += 1;
        }
        '}' if *depth > 0 => {
            *depth -= 1;
            if *depth != 0 {
                return;
            }
            if let Some(pair) = obj_start
                .take()
                .and_then(|s| parse_asset_obj(&slice[s..=idx]))
            {
                out.push(pair);
            }
        }
        _ => {}
    }
}

fn parse_asset_obj(obj: &str) -> Option<(String, String)> {
    Some((
        extract_json_string(obj, "name")?,
        extract_json_string(obj, "browser_download_url")?,
    ))
}
