use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use laravel::console::{Console, command};

const DOMAIN_AGGREGATE: &str = include_str!("stubs/domain_aggregate.stub");
const APPLICATION_CREATE: &str = include_str!("stubs/application_create.stub");
const APPLICATION_PORT: &str = include_str!("stubs/application_port.stub");
const INFRASTRUCTURE_AGGREGATE: &str = include_str!("stubs/infrastructure_aggregate.stub");
const MIGRATION: &str = include_str!("stubs/migration.stub");
const COMPOSITION: &str = include_str!("stubs/composition.stub");

const RESERVED: [&str; 5] = ["shared", "ports", "testing", "outbox", "app"];

/// Scaffold an aggregate across the domain, application and infrastructure crates.
#[command("make:module")]
async fn make_module(
    /// The aggregate's name in snake case, such as `invoice`.
    aggregate: String,
    /// The bounded context it belongs to, such as `billing`. Created when missing.
    #[arg(long)]
    context: String,
    /// The table name; the aggregate's name plus an `s` by default.
    #[arg(long)]
    table: Option<String>,
    /// The project root to write into.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    console: &mut Console,
) -> laravel::Result<u8> {
    for (label, name) in [("aggregate", &aggregate), ("context", &context)] {
        if !is_snake_case(name) || RESERVED.contains(&name.as_str()) {
            console.error(format!(
                "The {label} `{name}` must be snake case and not one of {RESERVED:?}."
            ));
            return Ok(1);
        }
    }

    let names = Names::new(&aggregate, &context, table.as_deref());
    let mut scaffold = Scaffold {
        root,
        names,
        touched: Vec::new(),
    };

    if let Err(message) = scaffold.run() {
        console.error(message);
        return Ok(1);
    }

    for file in &scaffold.touched {
        console.line(format!("  {file}"));
    }

    if !scaffold.format() {
        console.warn("rustfmt was not available: run `cargo fmt --all` before committing.");
    }

    let Names { aggregate, table, .. } = &scaffold.names;
    console.success(format!("Scaffolded `{aggregate}` in the `{context}` context."));
    console.line(String::new());
    console.line("Next steps:");
    console.line("  1. cargo test -p domain -p application");
    console.line(format!("  2. laravel migrate   (creates the `{table}` table)"));
    console.line(format!(
        "  3. Add a handler in src/http/handlers/api/ calling `use_cases::create_{aggregate}()`,"
    ));
    console.line("     route it in src/routes/api.rs, and list it in `ApiDoc` (src/http/openapi.rs).");
    console.line(format!(
        "  4. Add a contract for `{}Repository` in core/application/src/testing/contract.rs.",
        scaffold.names.pascal
    ));

    Ok(0)
}

struct Names {
    aggregate: String,
    pascal: String,
    plural: String,
    context: String,
    context_pascal: String,
    table: String,
}

impl Names {
    fn new(aggregate: &str, context: &str, table: Option<&str>) -> Self {
        Self {
            aggregate: aggregate.to_owned(),
            pascal: pascal(aggregate),
            plural: format!("{aggregate}s"),
            context: context.to_owned(),
            context_pascal: pascal(context),
            table: table.map_or_else(|| format!("{aggregate}s"), str::to_owned),
        }
    }

    fn render(&self, stub: &str) -> String {
        stub.replace("{{Aggregate}}", &self.pascal)
            .replace("{{aggregates}}", &self.plural)
            .replace("{{aggregate}}", &self.aggregate)
            .replace("{{Context}}", &self.context_pascal)
            .replace("{{context}}", &self.context)
            .replace("{{table}}", &self.table)
    }
}

struct Scaffold {
    root: PathBuf,
    names: Names,
    touched: Vec<String>,
}

impl Scaffold {
    fn run(&mut self) -> Result<(), String> {
        let Names {
            aggregate,
            pascal,
            context,
            context_pascal,
            ..
        } = &self.names;
        let (aggregate, pascal, context, context_pascal) = (
            aggregate.clone(),
            pascal.clone(),
            context.clone(),
            context_pascal.clone(),
        );

        let domain = format!("core/domain/src/{context}");
        let application = format!("core/application/src/{context}");
        let infrastructure = format!("core/infrastructure/src/{context}");

        for file in [
            format!("{domain}/{aggregate}.rs"),
            format!("{application}/create_{aggregate}.rs"),
            format!("{infrastructure}/{aggregate}.rs"),
        ] {
            if self.root.join(&file).exists() {
                return Err(format!("`{file}` already exists; nothing was written."));
            }
        }

        self.create(
            &format!("{domain}/{aggregate}.rs"),
            &self.names.render(DOMAIN_AGGREGATE),
        )?;
        self.extend_module(
            &format!("{domain}/mod.rs"),
            &format!("//! {context_pascal}: describe this bounded context here.\n"),
            &format!("mod {aggregate};\n\npub use {aggregate}::{{{pascal}, {pascal}Error, {pascal}Event, {pascal}Id, {pascal}Name}};\n"),
        )?;
        self.declare_context("core/domain/src/lib.rs")?;

        self.create(
            &format!("{application}/create_{aggregate}.rs"),
            &self.names.render(APPLICATION_CREATE),
        )?;
        self.extend_module(
            &format!("{application}/ports.rs"),
            &format!("//! Ports of the {context} context.\n"),
            &self.names.render(APPLICATION_PORT),
        )?;
        self.extend_module(
            &format!("{application}/mod.rs"),
            &format!("//! {context_pascal} use cases.\n\npub mod ports;\n"),
            &format!(
                "mod create_{aggregate};\n\npub use create_{aggregate}::{{Create{pascal}, Create{pascal}Command, {pascal}Output}};\n"
            ),
        )?;
        self.declare_context("core/application/src/lib.rs")?;

        self.create(
            &format!("{infrastructure}/{aggregate}.rs"),
            &self.names.render(INFRASTRUCTURE_AGGREGATE),
        )?;
        self.extend_module(
            &format!("{infrastructure}/mod.rs"),
            &format!(
                "//! {context_pascal} adapters.\n\n\
                 /// Delivers this context's outbox messages: dispatch framework events and jobs here.\n\
                 pub(crate) async fn deliver(message: &crate::outbox::OutboxMessageModel) -> laravel::Result<()> {{\n    \
                 tracing::info!(event = message.event_type, aggregate = %message.aggregate_id, \"{context} event delivered\");\n\n    \
                 Ok(())\n}}\n"
            ),
            &format!("mod {aggregate};\n\npub use {aggregate}::{{{pascal}Model, Laravel{pascal}Repository, Outbox{pascal}Events}};\n"),
        )?;
        self.declare_context("core/infrastructure/src/lib.rs")?;
        self.route_outbox()?;

        let stamp = laravel::now().strftime("%Y_%m_%d_%H%M%S").to_string();
        self.create(
            &format!("database/migrations/{stamp}_create_{}_table.rs", self.names.table),
            &self.names.render(MIGRATION),
        )?;

        self.append_unless(
            "src/use_cases.rs",
            &format!("fn create_{aggregate}("),
            &self.names.render(COMPOSITION),
        )
    }

    /// Formats every Rust file written, with the project's `rustfmt.toml`.
    fn format(&self) -> bool {
        let files: Vec<&str> = self
            .touched
            .iter()
            .filter_map(|entry| entry.split_whitespace().last())
            .filter(|file| file.ends_with(".rs"))
            .collect();

        Command::new("rustfmt")
            .args(["--edition", "2024"])
            .args(&files)
            .current_dir(&self.root)
            .status()
            .is_ok_and(|status| status.success())
    }

    fn path(&self, file: &str) -> PathBuf {
        self.root.join(file)
    }

    fn create(&mut self, file: &str, contents: &str) -> Result<(), String> {
        let path = self.path(file);
        fs::create_dir_all(path.parent().unwrap()).map_err(|error| format!("{file}: {error}"))?;
        fs::write(&path, contents).map_err(|error| format!("{file}: {error}"))?;
        self.touched.push(format!("created  {file}"));

        Ok(())
    }

    /// Appends `addition` to a module file, creating it with `header` first when it is missing.
    fn extend_module(&mut self, file: &str, header: &str, addition: &str) -> Result<(), String> {
        let path = self.path(file);

        if path.exists() {
            let existing = read(&path)?;
            write(&path, &format!("{}\n{addition}", existing.trim_end()))?;
            self.touched.push(format!("updated  {file}"));
            return Ok(());
        }

        self.create(file, &format!("{header}\n{addition}"))
    }

    fn declare_context(&mut self, lib: &str) -> Result<(), String> {
        let declaration = format!("pub mod {};", self.names.context);
        let path = self.path(lib);
        let source = read(&path)?;

        if source.lines().any(|line| line.trim() == declaration) {
            return Ok(());
        }

        let mut lines: Vec<&str> = source.lines().collect();
        let position = lines
            .iter()
            .rposition(|line| line.starts_with("pub mod "))
            .map_or(lines.len(), |index| index + 1);
        lines.insert(position, &declaration);
        write(&path, &(lines.join("\n") + "\n"))?;
        self.touched.push(format!("updated  {lib}"));

        Ok(())
    }

    fn route_outbox(&mut self) -> Result<(), String> {
        let file = "core/infrastructure/src/outbox/mod.rs";
        let context = &self.names.context;
        let arm = format!("        Some((\"{context}\", _)) => crate::{context}::deliver(message).await,");
        let path = self.path(file);
        let source = read(&path)?;

        if source.contains(&format!("Some((\"{context}\", _))")) {
            return Ok(());
        }

        let fallback = source
            .lines()
            .position(|line| {
                // rustfmt may wrap the arm's message onto the next lines...
                line.trim_start().starts_with("_ => Err(laravel::Error::msg(format!(")
            })
            .ok_or_else(|| format!("{file}: could not find the delivery fallback arm"))?;
        let mut lines: Vec<&str> = source.lines().collect();
        lines.insert(fallback, &arm);
        write(&path, &(lines.join("\n") + "\n"))?;
        self.touched.push(format!("updated  {file}"));

        Ok(())
    }

    fn append_unless(&mut self, file: &str, marker: &str, addition: &str) -> Result<(), String> {
        let path = self.path(file);
        let source = read(&path)?;

        if source.contains(marker) {
            return Ok(());
        }

        write(&path, &format!("{}\n{addition}", source.trim_end()))?;
        self.touched.push(format!("updated  {file}"));

        Ok(())
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn write(path: &Path, contents: &str) -> Result<(), String> {
    fs::write(path, contents).map_err(|error| format!("{}: {error}", path.display()))
}

fn is_snake_case(name: &str) -> bool {
    name.starts_with(|character: char| character.is_ascii_lowercase())
        && name
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_')
}

fn pascal(snake: &str) -> String {
    snake
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            characters
                .next()
                .map(|first| first.to_ascii_uppercase().to_string() + characters.as_str())
                .unwrap_or_default()
        })
        .collect()
}
