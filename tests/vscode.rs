mod common;

use common::{contrast_ratio, hex_to_lower, is_valid_hex};
use serde_json::Value as JsonValue;

const DARK: &str = include_str!("../vscode/themes/warm-burnout-dark.json");
const LIGHT: &str = include_str!("../vscode/themes/warm-burnout-light.json");
const PACKAGE: &str = include_str!("../vscode/package.json");

fn parse_theme(src: &str) -> JsonValue {
  serde_json::from_str(src).expect("invalid JSON")
}

fn get_color<'a>(theme: &'a JsonValue, key: &str) -> &'a str {
  theme["colors"][key]
    .as_str()
    .unwrap_or_else(|| panic!("missing color key: {key}"))
}

fn blend_highlight(overlay: &str, background: &str) -> String {
  let byte = |hex: &str, i| u32::from_str_radix(&hex[i..i + 2], 16).unwrap();
  assert_eq!(overlay.len(), 9, "terminal matches need transparency: {overlay}");
  let alpha = byte(overlay, 7);
  assert!(alpha < 255, "opaque terminal match: {overlay}");
  let channel = |i| (byte(overlay, i) * alpha + byte(background, i) * (255 - alpha) + 127) / 255;
  format!("#{:02x}{:02x}{:02x}", channel(1), channel(3), channel(5))
}

#[test]
fn terminal_find_matches_stand_out_and_remain_readable() {
  for (variant, src, minimum) in [("dark", DARK, 7.0), ("light", LIGHT, 4.5)] {
    let theme = parse_theme(src);
    let bg = get_color(&theme, "terminal.background");
    let fg = get_color(&theme, "terminal.foreground");
    for key in ["terminal.findMatch", "terminal.findMatchHighlight"] {
      let fill = blend_highlight(get_color(&theme, &format!("{key}Background")), bg);
      let border = get_color(&theme, &format!("{key}Border"));
      let visibility = contrast_ratio(&fill, bg);
      let text = contrast_ratio(fg, &fill);
      let outline = contrast_ratio(border, &fill);
      assert!(
        visibility >= 1.35,
        "{variant} {key} against terminal: {visibility:.2}:1"
      );
      assert!(text >= minimum, "{variant} {key} text: {text:.2}:1");
      assert!(outline >= 3.0, "{variant} {key} border: {outline:.2}:1");
    }
  }
}

#[test]
fn dark_is_valid_json() {
  parse_theme(DARK);
}

#[test]
fn light_is_valid_json() {
  parse_theme(LIGHT);
}

#[test]
fn dark_has_required_fields() {
  let v = parse_theme(DARK);
  assert!(v.get("colors").is_some(), "missing 'colors'");
  assert!(v.get("tokenColors").is_some(), "missing 'tokenColors'");
  assert_eq!(v["type"].as_str(), Some("dark"));
}

#[test]
fn light_has_required_fields() {
  let v = parse_theme(LIGHT);
  assert!(v.get("colors").is_some(), "missing 'colors'");
  assert!(v.get("tokenColors").is_some(), "missing 'tokenColors'");
  assert_eq!(v["type"].as_str(), Some("light"));
}

#[test]
fn package_json_references_both_themes() {
  let v: JsonValue = serde_json::from_str(PACKAGE).expect("invalid package.json");
  let themes = v["contributes"]["themes"].as_array().expect("missing themes array");
  assert!(themes.len() >= 2, "expected at least 2 themes");

  let labels: Vec<&str> = themes.iter().filter_map(|t| t["label"].as_str()).collect();
  assert!(labels.contains(&"Warm Burnout Dark"), "missing dark theme label");
  assert!(labels.contains(&"Warm Burnout Light"), "missing light theme label");
}

#[test]
fn package_json_theme_paths_exist() {
  let v: JsonValue = serde_json::from_str(PACKAGE).expect("invalid package.json");
  let themes = v["contributes"]["themes"].as_array().unwrap();
  for theme in themes {
    let path = theme["path"].as_str().expect("theme missing path");
    assert!(
      path.contains("warm-burnout-"),
      "theme path should reference warm-burnout files: {path}"
    );
  }
}

#[test]
fn dark_colors_are_valid_hex() {
  let v = parse_theme(DARK);
  let colors = v["colors"].as_object().expect("colors is not an object");
  for (key, val) in colors {
    if let Some(hex) = val.as_str() {
      if hex.is_empty() {
        continue;
      }
      assert!(is_valid_hex(hex), "{key}: '{hex}' is not valid hex");
    }
  }
}

#[test]
fn light_colors_are_valid_hex() {
  let v = parse_theme(LIGHT);
  let colors = v["colors"].as_object().expect("colors is not an object");
  for (key, val) in colors {
    if let Some(hex) = val.as_str() {
      if hex.is_empty() {
        continue;
      }
      assert!(is_valid_hex(hex), "{key}: '{hex}' is not valid hex");
    }
  }
}

#[test]
fn dark_background_is_canonical() {
  let v = parse_theme(DARK);
  assert_eq!(hex_to_lower(get_color(&v, "editor.background")), "#1a1510");
}

#[test]
fn light_background_is_canonical() {
  let v = parse_theme(LIGHT);
  assert_eq!(hex_to_lower(get_color(&v, "editor.background")), "#f5ede0");
}

#[test]
fn dark_foreground_is_canonical() {
  let v = parse_theme(DARK);
  assert_eq!(hex_to_lower(get_color(&v, "editor.foreground")), "#bfbdb6");
}

#[test]
fn light_foreground_is_canonical() {
  let v = parse_theme(LIGHT);
  assert_eq!(hex_to_lower(get_color(&v, "editor.foreground")), "#3a3630");
}

#[test]
fn token_colors_have_valid_structure() {
  for (name, src) in [("dark", DARK), ("light", LIGHT)] {
    let v = parse_theme(src);
    let tokens = v["tokenColors"]
      .as_array()
      .unwrap_or_else(|| panic!("{name}: tokenColors not an array"));
    assert!(!tokens.is_empty(), "{name}: tokenColors is empty");
    for (i, token) in tokens.iter().enumerate() {
      assert!(
        token.get("scope").is_some() || token.get("settings").is_some(),
        "{name}: tokenColors[{i}] missing both scope and settings"
      );
      if let Some(settings) = token.get("settings") {
        assert!(
          settings.is_object(),
          "{name}: tokenColors[{i}].settings is not an object"
        );
      }
    }
  }
}

#[test]
fn dark_and_light_have_same_color_keys() {
  let dark = parse_theme(DARK);
  let light = parse_theme(LIGHT);
  let dark_keys: Vec<&str> = dark["colors"].as_object().unwrap().keys().map(|k| k.as_str()).collect();
  let light_keys: Vec<&str> = light["colors"]
    .as_object()
    .unwrap()
    .keys()
    .map(|k| k.as_str())
    .collect();
  for key in &dark_keys {
    assert!(light_keys.contains(key), "dark has '{key}' but light does not");
  }
  for key in &light_keys {
    assert!(dark_keys.contains(key), "light has '{key}' but dark does not");
  }
}

#[test]
fn no_pure_black_background() {
  let v = parse_theme(DARK);
  let bg = hex_to_lower(get_color(&v, "editor.background"));
  assert_ne!(bg, "#000000", "dark background must not be pure black");
}

#[test]
fn no_pure_white_background() {
  let v = parse_theme(LIGHT);
  let bg = hex_to_lower(get_color(&v, "editor.background"));
  assert_ne!(bg, "#ffffff", "light background must not be pure white");
}
