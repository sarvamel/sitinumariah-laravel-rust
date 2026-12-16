/// Uppercase the first character of `text` when `enabled` is set.
pub(crate) fn capitalize_first(text: String, enabled: bool) -> String {
    if !enabled {
        return text;
    }

    let mut chars = text.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}
