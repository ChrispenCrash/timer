use std::time::Duration;

/// Parse a Go-style duration string (compatible with `time.ParseDuration`).
///
/// Supported units: "ns", "us" (or "µs"), "ms", "s", "m", "h".
/// Bare numbers default to seconds.
pub fn parse(input: &str) -> Result<Duration, String> {
    let mut s = input.trim().to_string();
    if s.is_empty() {
        return Err("empty duration".into());
    }

    if s.parse::<f64>().is_ok() {
        s.push('s');
    }

    let mut total_ns: i128 = 0;
    let mut rest = s.as_str();

    while !rest.is_empty() {
        let unit_start = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != '+')
            .ok_or_else(|| format!("invalid duration {input}"))?;

        let (number, unit_and_rest) = rest.split_at(unit_start);
        if number.is_empty() {
            return Err(format!("invalid duration {input}"));
        }

        let value: f64 = number
            .parse()
            .map_err(|_| format!("invalid duration {input}"))?;

        let (unit, remaining) = parse_unit(unit_and_rest).ok_or_else(|| format!("invalid duration {input}"))?;
        let unit_ns = unit_nanos(unit)?;
        total_ns += (value * unit_ns as f64) as i128;

        rest = remaining;
    }

    if total_ns < 0 {
        return Err(format!("invalid duration {input}"));
    }

    Ok(Duration::from_nanos(total_ns as u64))
}

fn parse_unit(s: &str) -> Option<(&str, &str)> {
    const UNITS: &[&str] = &["ns", "us", "µs", "ms", "s", "m", "h"];
    for unit in UNITS {
        if let Some(rest) = s.strip_prefix(unit) {
            return Some((unit, rest));
        }
    }
    None
}

fn unit_nanos(unit: &str) -> Result<u64, String> {
    match unit {
        "ns" => Ok(1),
        "us" | "µs" => Ok(1_000),
        "ms" => Ok(1_000_000),
        "s" => Ok(1_000_000_000),
        "m" => Ok(60 * 1_000_000_000),
        "h" => Ok(60 * 60 * 1_000_000_000),
        _ => Err(format!("unknown unit {unit}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_number_defaults_to_seconds() {
        assert_eq!(parse("5").unwrap(), Duration::from_secs(5));
    }

    #[test]
    fn parses_units() {
        assert_eq!(parse("5s").unwrap(), Duration::from_secs(5));
        assert_eq!(parse("2m").unwrap(), Duration::from_secs(120));
        assert_eq!(parse("1h30m").unwrap(), Duration::from_secs(5400));
    }
}
