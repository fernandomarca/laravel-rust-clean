//! The generators. Each only adds to a [`Plan`]; nothing is written until every step succeeded.

use crate::names::Names;
use crate::plan::Plan;

const DOMAIN_AGGREGATE: &str = include_str!("../templates/domain_aggregate.stub");
const APPLICATION_CREATE: &str = include_str!("../templates/application_create.stub");
const APPLICATION_PORT: &str = include_str!("../templates/application_port.stub");
const INFRASTRUCTURE_AGGREGATE: &str = include_str!("../templates/infrastructure_aggregate.stub");
const MIGRATION: &str = include_str!("../templates/migration.stub");
const COMPOSITION: &str = include_str!("../templates/composition.stub");
const APPLICATION_GET: &str = include_str!("../templates/application_get.stub");
const COMPOSITION_GET: &str = include_str!("../templates/composition_get.stub");
const HTTP_CONTEXT: &str = include_str!("../templates/http_context.stub");
const HTTP_RESOURCE: &str = include_str!("../templates/http_resource.stub");
const ROUTES_CONTEXT: &str = include_str!("../templates/routes_context.stub");
const FEATURE_TEST: &str = include_str!("../templates/feature_test.stub");
const USE_CASE_COMMAND: &str = include_str!("../templates/use_case_command.stub");
const USE_CASE_QUERY: &str = include_str!("../templates/use_case_query.stub");
const COMPOSITION_COMMAND: &str = include_str!("../templates/composition_command.stub");
const COMPOSITION_QUERY: &str = include_str!("../templates/composition_query.stub");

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

/// A use case skeleton in an existing context: a command run inside the unit of work, or a query
/// with `query` set, plus its composition function.
pub fn use_case(plan: &mut Plan, names: &Names, query: bool) -> Result<(), String> {
    let Names {
        aggregate: action,
        pascal,
        context,
        ..
    } = names;

    require(plan, &format!("core/domain/src/{context}/mod.rs"), || {
        format!("the `{context}` context does not exist; run `lrc g context {context}` first")
    })?;

    let (template, composition, input) = if query {
        (USE_CASE_QUERY, COMPOSITION_QUERY, "Query")
    } else {
        (USE_CASE_COMMAND, COMPOSITION_COMMAND, "Command")
    };

    plan.create(
        &format!("core/application/src/{context}/{action}.rs"),
        names.render(template),
    )?;
    plan.append(
        &format!("core/application/src/{context}/mod.rs"),
        "",
        &format!("mod {action};\n\npub use {action}::{{{pascal}, {pascal}{input}, {pascal}Output}};\n"),
    )?;
    plan.append(&format!("src/use_cases/{context}.rs"), "", &names.render(composition))
}

/// The `/api` resource of a generated aggregate: a `Get` use case, `store` and `show` handlers
/// described in OpenAPI, their routes and a feature test. Builds the context's HTTP modules on
/// its first resource.
pub fn resource(plan: &mut Plan, names: &Names) -> Result<(), String> {
    let Names {
        aggregate,
        pascal,
        plural,
        context,
        url,
        ..
    } = names;

    require(
        plan,
        &format!("core/application/src/{context}/create_{aggregate}.rs"),
        || {
            format!(
                "`{aggregate}` is not an aggregate of `{context}`; run `lrc g aggregate {aggregate} -c {context}` first"
            )
        },
    )?;

    plan.create(
        &format!("core/application/src/{context}/get_{aggregate}.rs"),
        names.render(APPLICATION_GET),
    )?;
    plan.append(
        &format!("core/application/src/{context}/mod.rs"),
        "",
        &format!("mod get_{aggregate};\n\npub use get_{aggregate}::{{Get{pascal}, Get{pascal}Query}};\n"),
    )?;
    plan.append(
        &format!("src/use_cases/{context}.rs"),
        "",
        &names.render(COMPOSITION_GET),
    )?;

    http_context(plan, names)?;

    let handlers = format!("src/http/handlers/api/{context}/mod.rs");
    plan.create(
        &format!("src/http/handlers/api/{context}/{plural}.rs"),
        names.render(HTTP_RESOURCE),
    )?;
    plan.insert_at_marker(&handlers, "handlers", &format!("pub mod {plural};"))?;
    plan.insert_at_marker(&handlers, "paths", &format!("{plural}::store,"))?;
    plan.insert_at_marker(&handlers, "paths", &format!("{plural}::show,"))?;
    plan.insert_at_marker(
        &handlers,
        "schemas",
        &format!("application::{context}::{pascal}Output,"),
    )?;
    plan.insert_at_marker(
        &handlers,
        "tags",
        &format!("(name = \"{plural}\", description = \"Creating and showing {plural} ({context} context)\"),"),
    )?;

    let routes = format!("src/routes/api/{context}.rs");
    plan.insert_at_marker(
        &routes,
        "routes",
        &format!("route.post(\"/{url}\", {context}::{plural}::store);"),
    )?;
    plan.insert_at_marker(
        &routes,
        "routes",
        &format!("route.get(\"/{url}/{{{aggregate}}}\", {context}::{plural}::show);"),
    )?;

    plan.create(&format!("tests/{plural}.rs"), names.render(FEATURE_TEST))
}

/// The context's HTTP modules, the first time one of its resources is generated: its handlers
/// module with its part of the OpenAPI document, and its routes, both registered at the edge.
fn http_context(plan: &mut Plan, names: &Names) -> Result<(), String> {
    let context = &names.context;
    let handlers = format!("src/http/handlers/api/{context}/mod.rs");

    if plan.exists(&handlers) {
        return Ok(());
    }

    plan.create(&handlers, names.render(HTTP_CONTEXT))?;
    plan.insert_at_marker(
        "src/http/handlers/api/mod.rs",
        "contexts",
        &format!("pub mod {context};"),
    )?;
    plan.insert_at_marker(
        "src/http/openapi.rs",
        "openapi",
        &format!(".merge_from(api::{context}::Api::openapi())"),
    )?;

    plan.create(&format!("src/routes/api/{context}.rs"), names.render(ROUTES_CONTEXT))?;
    plan.insert_at_marker("src/routes/api.rs", "contexts", &format!("mod {context};"))?;
    plan.insert_at_marker("src/routes/api.rs", "routes", &format!("{context}::routes(route);"))
}

fn require(plan: &Plan, file: &str, message: impl FnOnce() -> String) -> Result<(), String> {
    if plan.exists(file) { Ok(()) } else { Err(message()) }
}
