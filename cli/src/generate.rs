//! The generators. Each only adds to a [`Plan`]; nothing is written until every step succeeded.

use crate::names::Names;
use crate::plan::Plan;

const DOMAIN_AGGREGATE: &str = include_str!("../templates/domain_aggregate.stub");
const APPLICATION_CREATE: &str = include_str!("../templates/application_create.stub");
const APPLICATION_PORT: &str = include_str!("../templates/application_port.stub");
const INFRASTRUCTURE_AGGREGATE: &str = include_str!("../templates/infrastructure_aggregate.stub");
const MIGRATION: &str = include_str!("../templates/migration.stub");
const COMPOSITION: &str = include_str!("../templates/composition.stub");

const CORE_CRATES: [&str; 3] = ["domain", "application", "infrastructure"];

/// A bounded context: a module in each core crate, declared in its `lib.rs`, the outbox route that
/// delivers its events, and its own composition module in `src/use_cases/`.
pub fn context(plan: &mut Plan, names: &Names) -> Result<(), String> {
    let Names {
        context,
        context_pascal,
        ..
    } = names;

    if plan.exists(&format!("core/domain/src/{context}/mod.rs")) {
        return Err(format!("the `{context}` context already exists; nothing was written"));
    }

    plan.create(
        &format!("core/domain/src/{context}/mod.rs"),
        format!("//! {context_pascal}: describe this bounded context here.\n"),
    )?;
    plan.create(
        &format!("core/application/src/{context}/mod.rs"),
        format!("//! {context_pascal} use cases.\n\npub mod ports;\n"),
    )?;
    plan.create(
        &format!("core/application/src/{context}/ports.rs"),
        format!("//! Ports of the {context} context.\n"),
    )?;
    plan.create(
        &format!("core/infrastructure/src/{context}/mod.rs"),
        format!(
            "//! {context_pascal} adapters.\n\n\
             /// Delivers this context's outbox messages: dispatch framework events and jobs here.\n\
             pub(crate) async fn deliver(message: &crate::outbox::OutboxMessageModel) -> laravel::Result<()> {{\n    \
             tracing::info!(event = message.event_type, aggregate = %message.aggregate_id, \"{context} event delivered\");\n\n    \
             Ok(())\n}}\n"
        ),
    )?;

    plan.create(
        &format!("src/use_cases/{context}.rs"),
        format!("//! Composition of the {context} context's use cases.\n"),
    )?;
    plan.insert_at_marker("src/use_cases/mod.rs", "contexts", &format!("pub mod {context};"))?;

    for krate in CORE_CRATES {
        plan.insert_at_marker(
            &format!("core/{krate}/src/lib.rs"),
            "contexts",
            &format!("pub mod {context};"),
        )?;
    }

    plan.insert_at_marker(
        "core/infrastructure/src/outbox/mod.rs",
        "deliver",
        &format!("Some((\"{context}\", _)) => crate::{context}::deliver(message).await,"),
    )
}

/// An aggregate in every layer, plus its migration and composition function. Creates the context
/// first when it is missing.
pub fn aggregate(plan: &mut Plan, names: &Names) -> Result<(), String> {
    let Names {
        aggregate,
        pascal,
        context,
        table,
        ..
    } = names;

    if !plan.exists(&format!("core/domain/src/{context}/mod.rs")) {
        self::context(plan, names)?;
    }

    let domain = format!("core/domain/src/{context}");
    let application = format!("core/application/src/{context}");
    let infrastructure = format!("core/infrastructure/src/{context}");

    plan.create(&format!("{domain}/{aggregate}.rs"), names.render(DOMAIN_AGGREGATE))?;
    plan.append(
        &format!("{domain}/mod.rs"),
        "",
        &format!("mod {aggregate};\n\npub use {aggregate}::{{{pascal}, {pascal}Error, {pascal}Event, {pascal}Id, {pascal}Name}};\n"),
    )?;

    plan.create(
        &format!("{application}/create_{aggregate}.rs"),
        names.render(APPLICATION_CREATE),
    )?;
    plan.append(&format!("{application}/ports.rs"), "", &names.render(APPLICATION_PORT))?;
    plan.append(
        &format!("{application}/mod.rs"),
        "",
        &format!("mod create_{aggregate};\n\npub use create_{aggregate}::{{Create{pascal}, Create{pascal}Command, {pascal}Output}};\n"),
    )?;

    plan.create(
        &format!("{infrastructure}/{aggregate}.rs"),
        names.render(INFRASTRUCTURE_AGGREGATE),
    )?;
    plan.append(
        &format!("{infrastructure}/mod.rs"),
        "",
        &format!("mod {aggregate};\n\npub use {aggregate}::{{{pascal}Model, Laravel{pascal}Repository, Outbox{pascal}Events}};\n"),
    )?;

    // Laravel names migrations after the current UTC time, so they run in creation order...
    let stamp = jiff::Timestamp::now().strftime("%Y_%m_%d_%H%M%S");
    plan.create(
        &format!("database/migrations/{stamp}_create_{table}_table.rs"),
        names.render(MIGRATION),
    )?;

    plan.append(&format!("src/use_cases/{context}.rs"), "", &names.render(COMPOSITION))
}
