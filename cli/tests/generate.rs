use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

/// The few files the generators edit, with their markers, as in a real project.
fn project() -> TempDir {
    let root = tempfile::tempdir().unwrap();

    for (file, contents) in [
        (
            "core/domain/src/lib.rs",
            "pub mod identity;\n// lrc:contexts\npub mod shared;\n",
        ),
        (
            "core/application/src/lib.rs",
            "pub mod identity;\n// lrc:contexts\npub mod ports;\n",
        ),
        (
            "core/infrastructure/src/lib.rs",
            "pub mod identity;\npub mod outbox;\n// lrc:contexts\n",
        ),
        (
            "core/infrastructure/src/outbox/mod.rs",
            "async fn deliver(message: &OutboxMessageModel) -> laravel::Result<()> {\n    match x {\n        Some((\"identity\", _)) => crate::identity::deliver(message).await,\n        // lrc:deliver\n        _ => Err(laravel::Error::msg(format!(\n            \"no context delivers `{}`\",\n            t\n        ))),\n    }\n}\n",
        ),
        (
            "src/http/handlers/api/mod.rs",
            "pub mod identity;\n// lrc:contexts\npub mod tokens;\n",
        ),
        (
            "src/http/openapi.rs",
            "pub fn document() -> OpenApi {\n    ApiDoc::openapi()\n        .merge_from(api::identity::Api::openapi())\n        // lrc:openapi\n}\n",
        ),
        (
            "src/routes/api.rs",
            "mod identity;\n// lrc:contexts\n\npub fn routes(route: &mut Router) {\n    route.group(|route| {\n        identity::routes(route);\n        // lrc:routes\n    });\n}\n",
        ),
        (
            "src/use_cases/mod.rs",
            "pub mod identity;\n// lrc:contexts\n\ntype Transaction = LaravelUnitOfWork;\n",
        ),
    ] {
        write(root.path(), file, contents);
    }
    fs::create_dir_all(root.path().join("database/migrations")).unwrap();

    root
}

fn lrc(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lrc"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap()
}

fn read(root: &Path, file: &str) -> String {
    fs::read_to_string(root.join(file)).unwrap()
}

fn write(root: &Path, file: &str, contents: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn declares(root: &Path, lib: &str, context: &str) -> usize {
    read(root, lib)
        .lines()
        .filter(|line| line.trim() == format!("pub mod {context};"))
        .count()
}

#[test]
fn a_context_gets_a_module_in_each_crate_and_an_outbox_route() {
    let project = project();
    let root = project.path();

    let output = lrc(root, &["g", "context", "billing"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(read(root, "core/domain/src/billing/mod.rs").starts_with("//! Billing"));
    assert!(read(root, "core/application/src/billing/mod.rs").contains("pub mod ports;"));
    assert!(root.join("core/application/src/billing/ports.rs").is_file());
    assert!(read(root, "core/infrastructure/src/billing/mod.rs").contains("pub(crate) async fn deliver"));
    assert!(read(root, "src/use_cases/billing.rs").starts_with("//! Composition of the billing context"));
    assert_eq!(
        declares(root, "src/use_cases/mod.rs", "billing"),
        1,
        "the composition module is declared"
    );
    for krate in ["domain", "application", "infrastructure"] {
        assert_eq!(
            declares(root, &format!("core/{krate}/src/lib.rs"), "billing"),
            1,
            "{krate}"
        );
    }

    let outbox = read(root, "core/infrastructure/src/outbox/mod.rs");
    let route = outbox
        .find("Some((\"billing\", _)) => crate::billing::deliver(message).await,")
        .expect("the outbox routes the context's events");
    assert!(
        route < outbox.find("// lrc:deliver").unwrap(),
        "the route goes before the marker"
    );
    assert!(
        outbox.contains("        Some((\"billing\""),
        "the route takes the marker's indentation"
    );
}

#[test]
fn an_existing_context_is_refused() {
    let project = project();
    lrc(project.path(), &["g", "context", "billing"]);

    let again = lrc(project.path(), &["g", "context", "billing"]);

    assert!(!again.status.success());
    assert!(stderr(&again).contains("already exists"));
}

#[test]
fn an_aggregate_is_generated_in_every_layer_creating_its_context() {
    let project = project();
    let root = project.path();

    let output = lrc(root, &["generate", "aggregate", "credit_note", "--context", "billing"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Generated `credit_note` in the `billing` context."));
    assert!(read(root, "core/domain/src/billing/credit_note.rs").contains("pub struct CreditNote {"));
    assert!(read(root, "core/domain/src/billing/mod.rs").contains("pub use credit_note::{"));
    assert!(
        read(root, "core/application/src/billing/create_credit_note.rs").contains("pub struct CreateCreditNoteCommand")
    );
    assert!(read(root, "core/application/src/billing/ports.rs").contains("pub trait CreditNoteRepository"));
    assert!(
        read(root, "core/infrastructure/src/billing/credit_note.rs").contains("#[model(table = \"credit_notes\")]")
    );
    assert!(read(root, "src/use_cases/billing.rs").contains("pub fn create_credit_note()"));
    assert_eq!(declares(root, "core/domain/src/lib.rs", "billing"), 1);

    let migrations: Vec<_> = fs::read_dir(root.join("database/migrations")).unwrap().collect();
    assert_eq!(migrations.len(), 1);
}

#[test]
fn a_second_aggregate_joins_the_existing_context() {
    let project = project();
    let root = project.path();
    lrc(root, &["g", "aggregate", "invoice", "-c", "billing"]);

    let output = lrc(root, &["g", "aggregate", "credit_note", "-c", "billing"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let module = read(root, "core/domain/src/billing/mod.rs");
    assert!(module.contains("mod invoice;") && module.contains("mod credit_note;"));
    assert_eq!(declares(root, "core/domain/src/lib.rs", "billing"), 1, "declared once");
    assert_eq!(
        read(root, "core/infrastructure/src/outbox/mod.rs")
            .matches("\"billing\"")
            .count(),
        1,
        "routed once"
    );
}

#[test]
fn an_existing_aggregate_is_never_overwritten() {
    let project = project();
    let root = project.path();
    lrc(root, &["g", "aggregate", "invoice", "-c", "billing"]);
    let before = read(root, "src/use_cases/billing.rs");

    let again = lrc(root, &["g", "aggregate", "invoice", "-c", "billing"]);

    assert!(!again.status.success());
    assert!(stderr(&again).contains("already exists"));
    assert_eq!(read(root, "src/use_cases/billing.rs"), before, "nothing was written");
}

#[test]
fn names_must_be_snake_case_and_not_reserved() {
    let project = project();

    for args in [
        ["g", "aggregate", "CreditNote", "-c", "billing"],
        ["g", "aggregate", "invoice", "-c", "shared"],
        ["g", "aggregate", "invoice_", "-c", "billing"],
    ] {
        let output = lrc(project.path(), &args);
        assert!(!output.status.success(), "{args:?}");
        assert!(stderr(&output).contains("snake case"), "{args:?}");
    }
}

#[test]
fn a_dry_run_lists_the_changes_and_writes_nothing() {
    let project = project();
    let root = project.path();

    let output = lrc(root, &["g", "aggregate", "invoice", "-c", "billing", "--dry-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("would create  core/domain/src/billing/invoice.rs"));
    assert!(stdout(&output).contains("would update  core/domain/src/lib.rs"));
    assert!(!root.join("core/domain/src/billing").exists());
}

#[test]
fn a_missing_marker_stops_the_generator_before_any_write() {
    let project = project();
    let root = project.path();
    write(root, "core/infrastructure/src/outbox/mod.rs", "async fn deliver() {}\n");

    let output = lrc(root, &["g", "context", "billing"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("no `// lrc:deliver` marker"));
    assert!(!root.join("core/domain/src/billing").exists(), "nothing was written");
}

#[test]
fn the_project_root_is_found_from_a_subdirectory() {
    let project = project();
    let root = project.path();

    let output = Command::new(env!("CARGO_BIN_EXE_lrc"))
        .args(["g", "context", "billing"])
        .current_dir(root.join("core/domain"))
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(root.join("core/domain/src/billing/mod.rs").is_file());
}

#[test]
fn a_resource_exposes_a_generated_aggregate_over_the_api() {
    let project = project();
    let root = project.path();
    lrc(root, &["g", "aggregate", "credit_note", "-c", "billing"]);

    let output = lrc(root, &["g", "resource", "credit_note", "-c", "billing"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(read(root, "core/application/src/billing/get_credit_note.rs").contains("pub struct GetCreditNote<R>"));
    assert!(
        read(root, "core/application/src/billing/mod.rs")
            .contains("pub use get_credit_note::{GetCreditNote, GetCreditNoteQuery};")
    );
    assert!(read(root, "src/use_cases/billing.rs").contains("pub fn get_credit_note()"));
    assert!(
        read(root, "src/http/handlers/api/billing/credit_notes.rs").contains("operation_id = \"credit_notes.store\"")
    );

    let handlers = read(root, "src/http/handlers/api/billing/mod.rs");
    for line in [
        "pub mod credit_notes;",
        "credit_notes::store,",
        "credit_notes::show,",
        "application::billing::CreditNoteOutput,",
        "(name = \"credit_notes\"",
    ] {
        assert!(handlers.contains(line), "the context's handlers module has `{line}`");
    }

    let routes = read(root, "src/routes/api/billing.rs");
    assert!(routes.contains("route.post(\"/credit-notes\", billing::credit_notes::store);"));
    assert!(routes.contains("route.get(\"/credit-notes/{credit_note}\", billing::credit_notes::show);"));
    assert!(read(root, "src/routes/api.rs").contains("        billing::routes(route);"));
    assert_eq!(declares(root, "src/http/handlers/api/mod.rs", "billing"), 1);
    assert!(read(root, "src/http/openapi.rs").contains(".merge_from(api::billing::Api::openapi())"));
    assert!(read(root, "tests/credit_notes.rs").contains("async fn a_credit_note_is_created_and_shown"));
}

#[test]
fn a_second_resource_joins_the_context_s_http_modules() {
    let project = project();
    let root = project.path();
    for args in [
        &["g", "aggregate", "invoice", "-c", "billing"][..],
        &["g", "resource", "invoice", "-c", "billing"],
        &["g", "aggregate", "credit_note", "-c", "billing"],
    ] {
        lrc(root, args);
    }

    let output = lrc(root, &["g", "resource", "credit_note", "-c", "billing"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        read(root, "src/routes/api.rs")
            .matches("billing::routes(route);")
            .count(),
        1
    );
    assert_eq!(
        read(root, "src/http/openapi.rs").matches("api::billing::Api").count(),
        1
    );
    let handlers = read(root, "src/http/handlers/api/billing/mod.rs");
    assert!(handlers.contains("pub mod invoices;") && handlers.contains("pub mod credit_notes;"));
}

#[test]
fn a_resource_needs_a_generated_aggregate_and_is_made_once() {
    let project = project();
    let root = project.path();

    let missing = lrc(root, &["g", "resource", "invoice", "-c", "billing"]);
    assert!(!missing.status.success());
    assert!(stderr(&missing).contains("lrc g aggregate invoice -c billing"));

    lrc(root, &["g", "aggregate", "invoice", "-c", "billing"]);
    lrc(root, &["g", "resource", "invoice", "-c", "billing"]);
    let again = lrc(root, &["g", "resource", "invoice", "-c", "billing"]);
    assert!(!again.status.success());
    assert!(stderr(&again).contains("already exists"));
}

#[test]
fn a_use_case_is_a_command_by_default_and_a_query_on_request() {
    let project = project();
    let root = project.path();
    lrc(root, &["g", "context", "billing"]);

    let command = lrc(root, &["g", "use-case", "approve_invoice", "-c", "billing"]);
    let query = lrc(root, &["g", "use-case", "find_invoices", "-c", "billing", "--query"]);

    assert!(command.status.success(), "{}", stderr(&command));
    assert!(query.status.success(), "{}", stderr(&query));
    assert!(read(root, "core/application/src/billing/approve_invoice.rs").contains("pub struct ApproveInvoice<U>"));
    assert!(read(root, "core/application/src/billing/find_invoices.rs").contains("pub struct FindInvoices;"));
    let module = read(root, "core/application/src/billing/mod.rs");
    assert!(module.contains("pub use approve_invoice::{ApproveInvoice, ApproveInvoiceCommand, ApproveInvoiceOutput};"));
    assert!(module.contains("pub use find_invoices::{FindInvoices, FindInvoicesOutput, FindInvoicesQuery};"));
    let composition = read(root, "src/use_cases/billing.rs");
    assert!(composition.contains("pub fn approve_invoice()") && composition.contains("pub fn find_invoices()"));
}

#[test]
fn a_use_case_needs_an_existing_context() {
    let project = project();

    let output = lrc(project.path(), &["g", "use-case", "approve_invoice", "-c", "billing"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("lrc g context billing"));
}

/// Generates into a copy of this repository and compiles the result. Slow, so CI runs it apart:
/// `cargo test -p lrc -- --ignored`.
#[test]
#[ignore = "copies the repository and compiles it"]
fn generated_code_compiles_and_passes_its_tests() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let copy = tempfile::tempdir().unwrap();
    copy_project(workspace, copy.path());
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| workspace.join("target"), PathBuf::from);

    for args in [
        &["g", "context", "shipping"][..],
        &["g", "aggregate", "invoice", "-c", "billing"],
        &["g", "aggregate", "credit_note", "-c", "billing"],
        &["g", "resource", "credit_note", "-c", "billing"],
        &["g", "use-case", "approve_invoice", "-c", "billing"],
        &["g", "use-case", "find_invoices", "-c", "billing", "--query"],
    ] {
        let output = lrc(copy.path(), args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    }

    for args in [
        &["check", "--workspace", "--all-targets"][..],
        &["test", "-p", "domain", "-p", "application"],
        &["test", "--test", "architecture"],
        &["test", "--test", "openapi", "every_operation_has_a_unique_id"],
    ] {
        let status = Command::new(env!("CARGO"))
            .args(args)
            .current_dir(copy.path())
            .env("CARGO_TARGET_DIR", &target)
            .status()
            .unwrap();
        assert!(status.success(), "cargo {args:?} failed on the generated code");
    }
}

/// Copies the repository without build output, dependencies, history or runtime files (it keeps
/// only the `.gitignore` files of `storage/`, which the project template lists).
fn copy_project(from: &Path, to: &Path) {
    copy_tree(from, to, false);
}

fn copy_tree(from: &Path, to: &Path, in_storage: bool) {
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap_or_default();
        if ["target", "node_modules", ".git"].contains(&name) {
            continue;
        }

        let destination = to.join(name);
        if entry.file_type().unwrap().is_dir() {
            fs::create_dir_all(&destination).unwrap();
            copy_tree(&entry.path(), &destination, in_storage || name == "storage");
        } else if !in_storage || name == ".gitignore" {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
}
