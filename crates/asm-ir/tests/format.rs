//! The format's two promises to clients that link their own SQLite: a v1
//! document reads and writes back unchanged, and this crate brings no
//! native library with it.

use asm_ir::{AgentKind, IR_VERSION, IrPart, IrRole, IrSession};

const V1: &str = include_str!("fixtures/session-v1.json");

#[test]
fn a_v1_document_round_trips_unchanged() {
    let session: IrSession = serde_json::from_str(V1).unwrap();
    assert_eq!((session.ir_version, IR_VERSION), (1, 1));
    assert_eq!(session.source.agent, AgentKind::ClaudeCode);
    assert_eq!(session.messages[1].role, IrRole::Assistant);
    assert!(matches!(&session.messages[1].parts[3], IrPart::Agent { transcript, .. } if transcript.len() == 1));

    let written = serde_json::to_value(&session).unwrap();
    let original: serde_json::Value = serde_json::from_str(V1).unwrap();
    assert_eq!(written, original);
}

/// A part type from a later asm reads as `Unknown` instead of failing the
/// whole document.
#[test]
fn a_part_from_a_later_version_is_unknown_not_an_error() {
    let later = V1.replacen(r#""type": "text", "text": "Two files.""#, r#""type": "hologram", "depth": 3"#, 1);
    let session: IrSession = serde_json::from_str(&later).unwrap();
    assert!(matches!(session.messages[1].parts[4], IrPart::Unknown));
}

/// The reason this crate exists: nothing it depends on, at any depth, links
/// a native library (SQLite above all), so it sits beside sqlx or any other
/// driver in one build.
#[test]
fn nothing_it_depends_on_links_a_native_library() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .args(["tree", "-p", "asm-ir", "-e", "normal,build", "--prefix", "none", "--format", "{p} {l}"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let tree = String::from_utf8(out.stdout).unwrap();
    assert!(tree.lines().count() > 3, "the tree was listed: {tree}");
    for line in tree.lines() {
        assert!(!line.to_ascii_lowercase().contains("sqlite"), "asm-ir must not pull in SQLite: {line}");
    }
}
