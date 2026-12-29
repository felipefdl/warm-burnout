mod common;

use std::collections::HashMap;

use common::{ghostty_ansi_color, is_valid_hex};

fn validate_theme(src: &str, ghostty: &str, background: &str, foreground: &str, cursor: &str) {
  let mut colors = HashMap::new();
  for line in src.lines().map(str::trim) {
    if line.is_empty() || line.starts_with('!') {
      continue;
    }
    let (key, value) = line
      .strip_prefix("*.")
      .and_then(|resource| resource.split_once(':'))
      .unwrap_or_else(|| panic!("invalid X resource: {line}"));
    let value = value.trim();
    assert!(value.len() == 7 && is_valid_hex(value), "invalid #RRGGBB: {line}");
    assert!(colors.insert(key, value).is_none(), "duplicate resource: {key}");
  }

  assert_eq!(colors["background"], background);
  assert_eq!(colors["foreground"], foreground);
  assert_eq!(colors["cursorColor"], cursor);
  for index in 0..16 {
    let key = format!("color{index}");
    let actual = colors.get(key.as_str()).unwrap_or_else(|| panic!("missing {key}"));
    assert!(
      actual.eq_ignore_ascii_case(&ghostty_ansi_color(ghostty, index)),
      "{key}: {actual} differs from Ghostty"
    );
  }
}

#[test]
fn dark_matches_canonical_and_ghostty_colors() {
  validate_theme(
    include_str!("../xresources/warm-burnout-dark.Xresources"),
    include_str!("../ghostty/warm-burnout-dark"),
    "#1a1510",
    "#bfbdb6",
    "#f5c56e",
  );
}

#[test]
fn light_matches_canonical_and_ghostty_colors() {
  validate_theme(
    include_str!("../xresources/warm-burnout-light.Xresources"),
    include_str!("../ghostty/warm-burnout-light"),
    "#F5EDE0",
    "#3a3630",
    "#8a6600",
  );
}
