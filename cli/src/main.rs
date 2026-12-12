//! `lrc`: creates and grows projects in the laravel-rust-clean architecture (ADR 0004). It only
//! edits files, so it is instant and works on a project that does not compile.

mod generate;
mod names;
mod new;
mod plan;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::names::Names;
use crate::plan::Plan;

#[derive(Parser)]
#[command(
    name = "lrc",
    version,
    about = "Create a laravel-rust-clean project and grow it one module at a time"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a project with the foundation and the `identity` context, and nothing else.
    New {
        /// The project's name, such as `shop` or `shop-api`; also its directory.
        name: String,
    },
    /// Generate code in the current project.
    #[command(visible_alias = "g")]
    Generate {
        #[command(subcommand)]
        what: Generate,
        /// The project root; found by walking up from the current directory by default.
        #[arg(long, global = true)]
        root: Option<PathBuf>,
        /// List the files that would change, without writing anything.
        #[arg(long, global = true)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum Generate {
    /// A bounded context: a module in each core crate and its outbox route.
    Context {
        /// Its name in snake case, such as `billing`.
        name: String,
    },
    /// An aggregate with its value object, event, port, use case, adapters, migration and
    /// composition. Creates the context when it is missing.
    Aggregate {
        /// Its name in snake case, such as `invoice`.
        name: String,
        /// The bounded context it belongs to, such as `billing`.
        #[arg(long, short)]
        context: String,
        /// The table name; the aggregate's name plus an `s` by default.
        #[arg(long)]
        table: Option<String>,
    },
    /// A use case skeleton (a command in the unit of work, or a query) and its composition.
    UseCase {
        /// Its action in snake case, such as `approve_invoice`.
        name: String,
        /// The bounded context it belongs to, such as `billing`.
        #[arg(long, short)]
        context: String,
        /// A read: no unit of work, a `Query` instead of a `Command`.
        #[arg(long)]
        query: bool,
    },
    /// The `/api` resource of an aggregate made by `g aggregate`: create and show handlers,
    /// OpenAPI, routes, a `Get` use case and a feature test.
    Resource {
        /// The aggregate's name in snake case, such as `invoice`.
        name: String,
        /// The bounded context it belongs to, such as `billing`.
        #[arg(long, short)]
        context: String,
    },
}

fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        Command::New { name } => new::project(&name),
        Command::Generate { what, root, dry_run } => run(what, root, dry_run),
    };

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(what: Generate, root: Option<PathBuf>, dry_run: bool) -> Result<(), String> {
    let root = match root {
        Some(root) => root,
        None => project_root()?,
    };
    let mut plan = Plan::new(root);

    let next_steps = match what {
        Generate::Context { name } => {
            let names = Names::new(&name, &name, None)?;
            generate::context(&mut plan, &names)?;
            format!("Generated the `{name}` context.")
        }
        Generate::Aggregate { name, context, table } => {
            let names = Names::new(&name, &context, table.as_deref())?;
            generate::aggregate(&mut plan, &names)?;
            aggregate_next_steps(&names)
        }
        Generate::UseCase { name, context, query } => {
            let names = Names::new(&name, &context, None)?;
            generate::use_case(&mut plan, &names, query)?;
            format!(
                "Generated the `{name}` use case in `{context}`; call it with `use_cases::{context}::{name}()`.\n\n\
                 Next: give it its fields and ports, then cargo test -p application."
            )
        }
        Generate::Resource { name, context } => {
            let names = Names::new(&name, &context, None)?;
            generate::resource(&mut plan, &names)?;
            format!(
                "Generated `/api/{url}` for `{name}` in `{context}`.\n\n\
                 Next steps:\n  \
                 1. laravel migrate   (if the `{table}` table is new)\n  \
                 2. cargo test --test {plural}   (and `cargo test --test openapi`)",
                url = names.url,
                table = names.table,
                plural = names.plural,
            )
        }
    };

    if dry_run {
        plan.preview();
        return Ok(());
    }

    plan.apply()?;
    println!("\n{next_steps}");

    Ok(())
}

fn aggregate_next_steps(names: &Names) -> String {
    let Names {
        aggregate,
        pascal,
        context,
        table,
        ..
    } = names;

    format!(
        "Generated `{aggregate}` in the `{context}` context.\n\n\
         Next steps:\n  \
         1. cargo test -p domain -p application\n  \
         2. laravel migrate   (creates the `{table}` table)\n  \
         3. Expose it over HTTP: lrc g resource {aggregate} -c {context}\n  \
         4. Add a contract for `{pascal}Repository` in core/application/src/testing/contract.rs.\n  \
         5. Add the new terms to docs/glossary.md and the context to docs/context-map.md."
    )
}

/// The nearest directory, from the current one up, that holds a laravel-rust-clean project.
fn project_root() -> Result<PathBuf, String> {
    let current = std::env::current_dir().map_err(|error| error.to_string())?;

    current
        .ancestors()
        .find(|directory| is_project(directory))
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            "not inside a laravel-rust-clean project (no core/domain/src/lib.rs above the current \
             directory); pass --root"
                .to_owned()
        })
}

fn is_project(directory: &Path) -> bool {
    directory.join("core/domain/src/lib.rs").is_file()
}
