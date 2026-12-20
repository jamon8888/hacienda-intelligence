use std::path::Path;
use std::process::Command;

use basemind::config;

/// Run `basemind --root <root> init --profile legal <extra args...>` and assert success.
fn run_legal_init(root: &Path, extra: &[&str]) -> String {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_basemind"));
    cmd.arg("--root").arg(root).arg("init").arg("--profile").arg("legal");
    for a in extra {
        cmd.arg(a);
    }
    let output = cmd.output().expect("spawn basemind init");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "init failed: status={:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    format!("{stdout}{stderr}")
}

#[test]
fn legal_profile_writes_correct_scaffold() {
    let dir = tempfile::tempdir().expect("create tempdir");
    let root = dir.path();

    // Run init with legal profile
    let out = run_legal_init(root, &["--yes"]);
    assert!(!out.contains("error"), "init should succeed");

    // Check that basemind.toml was written
    let config_path = config::config_path(root);
    assert!(config_path.exists(), "basemind.toml should exist");

    let cfg = config::load(root).expect("config should load");

    // Check legal profile settings
    assert!(cfg.documents.embed, "embed should be true in legal profile");
    assert!(cfg.documents.ner.enabled, "NER should be enabled in legal profile");
    assert_eq!(
        cfg.resources.max_concurrent_documents, 1,
        "max_concurrent_documents should be 1 in legal profile"
    );
    assert!(
        !cfg.resources.keep_models_warm,
        "keep_models_warm should be false in legal profile"
    );
    assert_eq!(
        cfg.resources.onnx_provider,
        config::OnnxProvider::Cpu,
        "onnx_provider should be Cpu in legal profile"
    );

    // Check extraction timeout is 900
    assert_eq!(
        cfg.documents.extraction_timeout_secs, 900,
        "extraction_timeout_secs should be 900 in legal profile"
    );

    // Check that the config contains the legal scaffold content
    let content = std::fs::read_to_string(&config_path).expect("read config");
    assert!(
        content.contains("Legal profile enforcement"),
        "config should contain legal enforcement comments"
    );
    assert!(
        content.contains("extract_archives = false"),
        "config should disable archive extraction"
    );
}

#[test]
fn legal_profile_is_idempotent() {
    let dir = tempfile::tempdir().expect("create tempdir");
    let root = dir.path();

    // First run
    let out1 = run_legal_init(root, &["--yes"]);
    assert!(!out1.contains("error"), "first init should succeed");

    // Second run (idempotent)
    let out2 = run_legal_init(root, &["--yes"]);
    assert!(!out2.contains("error"), "second init should succeed");

    // Config should be unchanged
    // Capture the full config file bytes after the first initialization
    let config_path = config::config_path(root);
    let cfg1_raw = std::fs::read_to_string(&config_path).expect("read config first time");
    // Capture the full config file bytes after the second initialization
    let cfg2_raw = std::fs::read_to_string(&config_path).expect("read config second time");
    // Compare key fields to ensure config is unchanged after second run
    let cfg1 = config::load(root).expect("load config first time");
    let cfg2 = config::load(root).expect("load config second time");
    let field_map = |c: &basemind::config::ConfigV1| {
        (
            c.scan.max_file_bytes,
            c.documents.embed,
            c.documents.ner.enabled,
            c.resources.max_concurrent_documents,
            c.resources.keep_models_warm,
            c.resources.onnx_provider,
        )
    };
    let v1 = field_map(&cfg1);
    let v2 = field_map(&cfg2);
    assert_eq!(v1, v2, "config should be unchanged after second run");
    // Full-file comparison: ensure no other fields changed between runs
    assert_eq!(
        cfg1_raw, cfg2_raw,
        "config should be unchanged after second run (full file)"
    );
}
