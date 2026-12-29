mod common;

use common::{contrast_ratio, is_valid_hex};
use serde_norway::Value;

fn validate_scheme(src: &str, name: &str, variant: &str, expected: [&str; 16], floor: f64) {
  let scheme: Value = serde_norway::from_str(src).expect("invalid scheme YAML");
  assert_eq!(scheme["system"], "base16");
  assert_eq!(scheme["name"], name);
  assert_eq!(scheme["variant"], variant);
  assert_eq!(scheme["author"], "Felipe Lima");
  let palette = scheme["palette"].as_mapping().expect("missing palette");
  assert_eq!(palette.len(), 16);
  let background = palette["base00"].as_str().expect("missing base00");
  let mut previous = 1.0;
  for (index, canonical) in expected.iter().enumerate() {
    let key = format!("base{index:02X}");
    let color = palette[key.as_str()]
      .as_str()
      .unwrap_or_else(|| panic!("missing {key}"));
    assert!(color.len() == 7 && is_valid_hex(color), "invalid {key}: {color}");
    assert_eq!(color, *canonical, "{key}");
    let ratio = contrast_ratio(color, background);
    if (1..=7).contains(&index) {
      assert!(ratio > previous, "{key} reverses the foreground ramp");
      previous = ratio;
    }
    if index == 5 || index >= 8 {
      assert!(ratio >= floor, "{key} contrast {ratio:.2}:1 is below {floor}:1");
    }
  }
}

#[test]
fn dark_matches_canonical_roles_and_contrast() {
  validate_scheme(
    include_str!("../base16/warm-burnout-dark.yaml"),
    "Warm Burnout Dark",
    "dark",
    [
      "#1a1510", "#222018", "#4c4126", "#b4a89c", "#c0b8aa", "#bfbdb6", "#c7c7c7", "#FAF6F0", "#dc9e92", "#d4a8b8",
      "#90aec0", "#b4bc78", "#96b898", "#ffb454", "#ff8f40", "#f29668",
    ],
    7.0,
  );
}

#[test]
fn light_matches_canonical_roles_and_contrast() {
  validate_scheme(
    include_str!("../base16/warm-burnout-light.yaml"),
    "Warm Burnout Light",
    "light",
    [
      "#F5EDE0", "#EDE6DA", "#E0C890", "#544c40", "#4c4126", "#3a3630", "#222018", "#14120f", "#8e4632", "#7e4060",
      "#285464", "#4d5c1a", "#286a48", "#855700", "#924800", "#8f4418",
    ],
    4.5,
  );
}
