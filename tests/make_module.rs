use std::fs;
use std::path::{Path, PathBuf};

use laravel::testing::prelude::*;

/// The few files the generator edits, as a fresh project has them.
fn skeleton(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("make-module-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);

    for (file, contents) in [
        ("core/domain/src/lib.rs", "pub mod identity;\npub mod shared;\n"),
        ("core/application/src/lib.rs", "pub mod identity;\npub mod ports;\n"),
        ("core/infrastructure/src/lib.rs", "pub mod identity;\npub mod outbox;\n"),
        (
            "core/infrastructure/src/outbox/mod.rs",
            "fn route() {\n    match x {\n        Some((\"identity\", _)) => crate::identity::deliver(message).await,\n        _ => Err(laravel::Error::msg(format!(\n            \"no context delivers `{}`\",\n            t\n        ))),\n    }\n}\n",
        ),
        ("src/use_cases.rs", "type Transaction = LaravelUnitOfWork;\n"),
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fs::create_dir_all(root.join("database/migrations")).unwrap();
    root
}

fn read(root: &Path, file: &str) -> String {
    fs::read_to_string(root.join(file)).unwrap()
}

#[laravel::test]
async fn it_scaffolds_an_aggregate_in_every_layer(app: Application) {
    let root = skeleton("scaffold");

    app.command_args([
        "make:module",
        "credit_note",
        "--context",
        "billing",
        "--root",
        root.to_str().unwrap(),
    ])
    .await
    .assert_exit_code(0)
    .assert_error_output_contains("Scaffolded `credit_note` in the `billing` context.");

    assert!(read(&root, "core/domain/src/billing/credit_note.rs").contains("pub struct CreditNote {"));
    assert!(read(&root, "core/domain/src/billing/mod.rs").contains("pub use credit_note::{"));
    assert!(
        read(&root, "core/application/src/billing/create_credit_note.rs")
            .contains("pub struct CreateCreditNoteCommand")
    );
    assert!(read(&root, "core/application/src/billing/ports.rs").contains("pub trait CreditNoteRepository"));
    assert!(
        read(&root, "core/infrastructure/src/billing/credit_note.rs").contains("#[model(table = \"credit_notes\")]")
    );
    assert!(read(&root, "src/use_cases.rs").contains("pub fn create_credit_note()"));

    for lib in [
        "core/domain/src/lib.rs",
        "core/application/src/lib.rs",
        "core/infrastructure/src/lib.rs",
    ] {
        assert!(
            read(&root, lib).lines().any(|line| line == "pub mod billing;"),
            "{lib} declares the context"
        );
    }

    let outbox = read(&root, "core/infrastructure/src/outbox/mod.rs");
    assert!(outbox.contains("Some((\"billing\", _)) => crate::billing::deliver(message).await,"));
    assert!(
        outbox.find("\"billing\"") < outbox.find("_ => Err"),
        "the new arm comes before the fallback"
    );

    let migrations: Vec<_> = fs::read_dir(root.join("database/migrations")).unwrap().collect();
    assert_eq!(migrations.len(), 1);

    let _ = fs::remove_dir_all(root);
}

#[laravel::test]
async fn it_refuses_to_overwrite_an_existing_aggregate(app: Application) {
    let root = skeleton("overwrite");
    let args = [
        "make:module",
        "invoice",
        "--context",
        "billing",
        "--root",
        root.to_str().unwrap(),
    ];

    app.command_args(args).await.assert_exit_code(0);
    app.command_args(args)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("already exists");

    let _ = fs::remove_dir_all(root);
}

#[laravel::test]
async fn it_rejects_names_that_are_not_snake_case(app: Application) {
    let root = skeleton("names");

    app.command_args([
        "make:module",
        "CreditNote",
        "--context",
        "billing",
        "--root",
        root.to_str().unwrap(),
    ])
    .await
    .assert_exit_code(1);
    app.command_args([
        "make:module",
        "invoice",
        "--context",
        "shared",
        "--root",
        root.to_str().unwrap(),
    ])
    .await
    .assert_exit_code(1);

    let _ = fs::remove_dir_all(root);
}
