use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;

fn make_repo(dir: &Path) {
    let repo = git2::Repository::init(dir).unwrap();
    let sig = git2::Signature::now("Test", "t@t.co").unwrap();
    std::fs::write(dir.join("main.rs"), "fn main() {}").unwrap();
    std::fs::write(dir.join("README.md"), "# test").unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new("main.rs")).unwrap();
    index.add_path(Path::new("README.md")).unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "feat: init", &tree, &[])
        .unwrap();
    // tag de release
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    repo.tag("v0.1.0", &head.as_object(), &sig, "release", false)
        .unwrap();
}

#[test]
fn generates_svg() {
    let dir = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    make_repo(dir.path());
    let out = outdir.path().join("ring.svg");
    let mut cmd = Command::cargo_bin("readme-ring").unwrap();
    cmd.arg(dir.path())
        .arg("--out")
        .arg(&out)
        .arg("--style")
        .arg("full");
    cmd.assert().success();
    let svg = std::fs::read_to_string(&out).unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("</svg>"));
    assert!(
        svg.len() < 20_000,
        "SVG debe ser < 20 KB, got {} bytes",
        svg.len()
    );
}

#[test]
fn print_metrics_json() {
    let dir = tempfile::tempdir().unwrap();
    make_repo(dir.path());
    let mut cmd = Command::cargo_bin("readme-ring").unwrap();
    cmd.arg(dir.path()).arg("--print-metrics");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"commits\": 1"))
        .stdout(predicate::str::contains("\"releases\": 1"))
        .stdout(predicate::str::contains("Rust"));
}

#[test]
fn check_detects_stale() {
    let dir = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap(); // fuera del repo para no alterar métricas
    make_repo(dir.path());
    let out = outdir.path().join("ring.svg");
    // primera generación
    Command::cargo_bin("readme-ring")
        .unwrap()
        .arg(dir.path())
        .arg("--out")
        .arg(&out)
        .assert()
        .success();
    // check debe pasar (está actualizado)
    Command::cargo_bin("readme-ring")
        .unwrap()
        .arg(dir.path())
        .arg("--out")
        .arg(&out)
        .arg("--check")
        .assert()
        .success();
    // ahora corromper el archivo → check debe fallar
    std::fs::write(&out, "<svg>stale</svg>").unwrap();
    Command::cargo_bin("readme-ring")
        .unwrap()
        .arg(dir.path())
        .arg("--out")
        .arg(&out)
        .arg("--check")
        .assert()
        .failure();
}

#[test]
fn deterministic_output() {
    let dir = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    make_repo(dir.path());
    let out1 = outdir.path().join("r1.svg");
    let out2 = outdir.path().join("r2.svg");
    Command::cargo_bin("readme-ring")
        .unwrap()
        .arg(dir.path())
        .arg("--out")
        .arg(&out1)
        .assert()
        .success();
    Command::cargo_bin("readme-ring")
        .unwrap()
        .arg(dir.path())
        .arg("--out")
        .arg(&out2)
        .assert()
        .success();
    assert_eq!(
        std::fs::read_to_string(&out1).unwrap(),
        std::fs::read_to_string(&out2).unwrap()
    );
}

#[test]
fn png_output() {
    let dir = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    make_repo(dir.path());
    let out = outdir.path().join("ring.svg");
    let mut cmd = Command::cargo_bin("readme-ring").unwrap();
    cmd.arg(dir.path()).arg("--out").arg(&out).arg("--png");
    cmd.assert().success();
    assert!(outdir.path().join("ring.png").exists());
}
