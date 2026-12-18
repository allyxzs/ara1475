//! Minimal JSON helpers (no external crates): parse cluster objects, escape strings.
use crate::nucleo::{parse_roman, Cluster};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"clusters":[{...}, ...]} (also accepts a bare array). Concentration
/// may be a roman string ("VIII") or a number (8).
pub fn parse_clusters(input: &str) -> Result<Vec<Cluster>, String> {
    // Collect innermost {...} objects that carry a "name".
    let bytes: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut char_pos: Vec<usize> = Vec::new(); // byte offset per char index
    let mut off = 0;
    for c in input.chars() {
        char_pos.push(off);
        off += c.len_utf8();
    }
    char_pos.push(off);
    for (i, c) in bytes.iter().enumerate() {
        match c {
            '{' => stack.push(i),
            '}' => {
                if let Some(s) = stack.pop() {
                    let obj = &input[char_pos[s]..char_pos[i + 1]];
                    if !obj[1..].contains('{') {
                        if let Some(name) = field_str(obj, "name") {
                            let concentration = match field_str(obj, "concentration") {
                                Some(r) => parse_roman(&r)
                                    .ok_or_else(|| format!("{}: bad concentration {}", name, r))?,
                                None => field_num(obj, "concentration")
                                    .ok_or_else(|| format!("{}: missing concentration", name))?
                                    as u8,
                            };
                            let req = |k: &str| {
                                field_num(obj, k)
                                    .ok_or_else(|| format!("{}: missing {}", name, k))
                            };
                            out.push(Cluster {
                                constellation: field_str(obj, "constellation")
                                    .unwrap_or_default(),
                                distance_kly: req("distance_kly")?,
                                magnitude: req("magnitude")?,
                                diameter_arcmin: req("diameter_arcmin")?,
                                concentration,
                                half_light_pc: req("half_light_pc")?,
                                mass_msun: req("mass_msun")?,
                                age_gyr: req("age_gyr")?,
                                name,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no clusters found".into());
    }
    Ok(out)
}

/// Optional top-level options: "sort", "max_distance_kly", "min_mass_msun".
pub fn parse_options(input: &str) -> (String, f64, f64) {
    (
        field_str(input, "sort").unwrap_or_else(|| "distance".into()),
        field_num(input, "max_distance_kly").unwrap_or(0.0),
        field_num(input, "min_mass_msun").unwrap_or(0.0),
    )
}
