use gaming_core::controllers::appearance::css_sanitizer::{
    sanitize_theme_css, validate_extension_id,
};

#[test]
fn css_sanitizer_blocks_dangerous_constructs_and_remote_urls() {
    let input = r#"
@import url("https://evil.example.com/x.css");
[data-go-slot="game-card"] {
  background-image: url("https://evil.example.com/bg.png");
  border-color: var(--color-accent);
  color: expression(alert(1));
  background: url("./assets/card-bg.png");
}
"#;

    let sanitized = sanitize_theme_css(input);
    assert!(!sanitized.contains("@import"));
    assert!(!sanitized.contains("evil.example.com"));
    assert!(!sanitized.contains("expression("));
    assert!(sanitized.contains("border-color: var(--color-accent);"));
    assert!(sanitized.contains(r#"url("./assets/card-bg.png")"#));
}

#[test]
fn extension_id_validation_rejects_path_traversal_and_uppercase() {
    assert!(validate_extension_id("cyber-neon_01").is_ok());
    assert!(validate_extension_id("../escape").is_err());
    assert!(validate_extension_id("MyTheme").is_err());
    assert!(validate_extension_id("").is_err());
}
