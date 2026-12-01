use crate::error::{CoreError, CoreResult};

/// Validates an extension identifier (`[a-z0-9-_]`, 1..=64 chars).
pub fn validate_extension_id(id: &str) -> CoreResult<()> {
    let trimmed = id.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(CoreError::Validation(
            "Extension ID must be between 1 and 64 characters".to_string(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(CoreError::Validation(
            "Extension ID may only contain lowercase letters, digits, '-' and '_'".to_string(),
        ));
    }
    Ok(())
}

/// Sanitizes theme CSS so it cannot import external stylesheets, execute legacy JS expressions,
/// or fetch remote URLs. Local `./assets/<file>` references are preserved for safe resolution.
pub fn sanitize_theme_css(raw_css: &str) -> String {
    let mut cleaned_lines = Vec::new();

    for line in raw_css.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.contains("@import")
            || lower.contains("javascript:")
            || lower.contains("expression(")
            || lower.contains("behavior:")
            || lower.contains("-moz-binding")
        {
            continue;
        }

        let sanitized = strip_remote_urls(line);
        cleaned_lines.push(sanitized);
    }

    cleaned_lines.join("\n")
}

fn strip_remote_urls(line: &str) -> String {
    let mut output = String::with_capacity(line.len());
    let mut rest = line;

    while let Some(pos) = find_ascii_case_insensitive(rest, "url(") {
        output.push_str(&rest[..pos]);
        let after_prefix = &rest[pos + 4..];
        if let Some(close_idx) = after_prefix.find(')') {
            let inner = after_prefix[..close_idx].trim();
            let unquoted = inner.trim_matches(|c| c == '\'' || c == '"').trim();
            let lower_inner = unquoted.to_ascii_lowercase();

            if lower_inner.starts_with("http://")
                || lower_inner.starts_with("https://")
                || lower_inner.starts_with("//")
                || lower_inner.starts_with("javascript:")
                || lower_inner.starts_with("data:text/html")
            {
                output.push_str("none");
            } else {
                output.push_str("url(");
                output.push_str(inner);
                output.push(')');
            }
            rest = &after_prefix[close_idx + 1..];
        } else {
            output.push_str("url(");
            rest = after_prefix;
        }
    }

    output.push_str(rest);
    output
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let h_bytes = haystack.as_bytes();
    let n_bytes = needle.as_bytes();
    if n_bytes.len() > h_bytes.len() {
        return None;
    }
    h_bytes
        .windows(n_bytes.len())
        .position(|window| window.eq_ignore_ascii_case(n_bytes))
}
