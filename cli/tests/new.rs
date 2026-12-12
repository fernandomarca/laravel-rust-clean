use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

fn lrc(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lrc"))
        .args(args)
        .current_dir(directory)
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn files(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "target") {
                continue;
            }
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

fn new_project(name: &str) -> (TempDir, PathBuf) {
    let parent = tempfile::tempdir().unwrap();
    let output = lrc(parent.path(), &["new", name]);
    assert!(output.status.success(), "{}", stderr(&output));
    let root = parent.path().join(name);

    (parent, root)
}

#[test]
fn a_new_project_holds_the_foundation_and_identity_but_not_the_example() {
    let (_parent, root) = new_project("demo-shop");
    let read = |file: &str| fs::read_to_string(root.join(file)).unwrap();

    for kept in [
        "core/domain/src/identity/user.rs",
        "core/infrastructure/src/outbox/mod.rs",
        "core/infrastructure/src/inbox/mod.rs",
        "src/http/handlers/api/identity/users.rs",
        "src/routes/api/identity.rs",
        "tests/architecture.rs",
        "docs/adr/0003-integration-between-contexts.md",
        "Dockerfile",
        ".github/workflows/ci.yml",
    ] {
        assert!(root.join(kept).is_file(), "{kept} is part of the foundation");
    }
    for left_out in [
        "core/domain/src/sales",
        "src/http/handlers/api/sales",
        "src/routes/api/sales.rs",
        "src/use_cases/sales.rs",
        "tests/orders.rs",
        "tests/departed_customers.rs",
        "cli",
        "docs/system-design.excalidraw",
        "LICENSE.md",
    ] {
        assert!(!root.join(left_out).exists(), "{left_out} stays out of new projects");
    }

    for file in files(&root) {
        let Ok(text) = fs::read_to_string(&file) else { continue };
        assert!(!text.contains("lrc:skip"), "{} keeps a skip marker", file.display());
    }

    assert!(read("Cargo.toml").contains("name = \"demo-shop\""));
    assert!(
        !read("Cargo.toml").contains("\"cli\""),
        "the CLI is not a member of new projects"
    );
    assert!(!read("Cargo.lock").contains("name = \"lrc\""));
    assert!(read(".env.example").starts_with("APP_NAME=\"Demo Shop\""));
    assert!(read("Dockerfile").contains("target/release/demo-shop"));
    assert!(read("README.md").starts_with("# demo-shop"));
    assert!(
        read("core/domain/src/lib.rs").contains("// lrc:contexts"),
        "generator markers stay"
    );
    assert!(read("core/infrastructure/src/outbox/mod.rs").contains("// lrc:consume"));
    assert_eq!(
        read("lrc.toml").lines().last().unwrap(),
        format!("template = \"{}\"", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn an_existing_directory_is_never_overwritten() {
    let parent = tempfile::tempdir().unwrap();
    fs::create_dir(parent.path().join("shop")).unwrap();

    let output = lrc(parent.path(), &["new", "shop"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("already exists"));
}

#[test]
fn names_must_be_valid_package_names() {
    let parent = tempfile::tempdir().unwrap();

    for name in ["Shop", "1shop", "shop app"] {
        let output = lrc(parent.path(), &["new", name]);
        assert!(!output.status.success(), "{name}");
        assert!(!parent.path().join(name).exists(), "{name}");
    }
}

/// Creates a project, checks it like CI does, grows it, and checks it again. Needs PostgreSQL:
/// the repository's `.env` is used when present, otherwise `DATABASE_URL` from the environment.
#[test]
#[ignore = "creates and compiles a whole project"]
fn a_new_project_passes_its_checks_and_keeps_passing_as_it_grows() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| workspace.join("target"), PathBuf::from);
    let (_parent, root) = new_project("shop");
    if workspace.join(".env").is_file() {
        fs::copy(workspace.join(".env"), root.join(".env")).unwrap();
    }

    let cargo = |args: &[&str]| {
        let status = Command::new(env!("CARGO"))
            .args(args)
            .current_dir(&root)
            .env("CARGO_TARGET_DIR", &target)
            .status()
            .unwrap();
        assert!(status.success(), "cargo {args:?} failed in the new project");
    };

    cargo(&["fmt", "--all", "--check"]);
    cargo(&[
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]);
    cargo(&["test", "--workspace"]);

    for args in [
        &["g", "aggregate", "invoice", "-c", "billing"][..],
        &["g", "aggregate", "credit_note", "-c", "billing"],
        &["g", "resource", "credit_note", "-c", "billing"],
        &["g", "use-case", "approve_invoice", "-c", "billing"],
        &["g", "use-case", "find_invoices", "-c", "billing", "--query"],
    ] {
        let output = lrc(&root, args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    }

    cargo(&["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]);
    cargo(&["test", "--workspace"]);
}
