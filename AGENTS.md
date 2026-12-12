# laravel-rust-clean

A full-stack Laravel for Rust boilerplate (Inertia + React + TypeScript + Tailwind) whose business rules live in a Clean Architecture and DDD core under `core/`, organized by bounded context (listed in `docs/context-map.md`). Read `docs/adr/`, `docs/context-map.md` and `docs/glossary.md` before changing the core.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`); each bounded context's `/api` routes live in `src/routes/api/<context>.rs`, registered inside the authenticated group.
- `src/http/handlers/` — Request handlers organized by resource; `/api` handlers live in `src/http/handlers/api/<context>/`, whose `mod.rs` holds that context's part of the OpenAPI document (`Api`).
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/use_cases/` — Composition root, one module per bounded context (`use_cases::<context>::<use_case>()`): wires each core use case to its framework adapters.
- `src/http/errors.rs` — Translates `ApplicationError` into HTTP responses (`.or_http()`).
- `src/http/openapi.rs` — The OpenAPI document (`utoipa`) for the `/api` routes, served at `/docs` to signed-in users: `document()` merges the edge's `ApiDoc` (version, tokens) with each context's `Api`.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
<!-- lrc:skip:start -->
- `cli/` — The `lrc` CLI (ADR 0004): creates projects and generates contexts and aggregates by editing files; never depends on the framework. `cli/template.manifest` lists what `lrc new` copies, and code between its skip marker comments (see the manifest) stays out of new projects.
<!-- lrc:skip:end -->
- `core/domain/src/<context>/` — Aggregates, value objects, domain events and rules; `shared/` is the shared kernel (`DomainRule`, `RuleKind`). Pure Rust: never depends on the framework.
- `core/application/src/<context>/` — Use cases (`<Action>Command` → `<Action>Output`) and the context's ports; `ports.rs` holds shared ports (`UnitOfWork`, `Clock`, `IdGenerator`, `EventPublisher<E>`); `Actor`, `ApplicationError`, `Page<T>`; the `testing` feature exposes fakes and port contract checks. Never depends on the framework.
- `core/infrastructure/src/<context>/` — Adapters implementing the ports with `laravel-rust`: `<Name>Model` models and factories, outbox publishers, integration events (`integration.rs`), framework events, jobs, listeners, outbox delivery, and consumers of other contexts' events (`consumers.rs`). `outbox/` stores, relays, retries and prunes events; `inbox/` keeps consumers idempotent; `shared/` holds the unit of work, clock and id generator.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test --workspace` (filter by name, e.g. `cargo test posts`); core only, without a database: `cargo test -p domain -p application`
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --workspace --all-targets -- -D warnings`
- Format Rust: `cargo fmt --all`
- Scaffold with the `lrc` CLI: `lrc g context <context>`, `lrc g aggregate <aggregate> -c <context>`, `lrc g resource <aggregate> -c <context>` (API handlers, routes, OpenAPI, feature test), `lrc g use-case <action> -c <context> [--query]`; add `--dry-run` to preview. It inserts code before `// lrc:<name>` marker comments: never remove them.
<!-- lrc:skip:start -->
- Install `lrc` from this repository with `cargo install --path cli`; create a project with `lrc new <name>`; its end-to-end tests (need PostgreSQL): `cargo test -p lrc -- --ignored`
- Code added to shared files for the `sales` example must sit between skip marker comments (see `cli/template.manifest`), or the CLI build fails.
<!-- lrc:skip:end -->
- Deliver pending outbox messages: `laravel outbox:relay` (scheduled every minute); resend set-aside ones: `laravel outbox:retry [--id <uuid>]`; delete old delivered ones: `laravel outbox:prune [--days 7]` (scheduled daily)
- Build the container image: `docker build .` (one image; the command picks the process)
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection. Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Modules with real business rules live in the `core/` crates (see `docs/adr/0001-clean-architecture-core.md`): rules in `domain`, orchestration in `application` behind ports, the framework only in `infrastructure` and `src/`. Simple CRUD and admin screens may use framework models directly—don't add ports or repositories there speculatively.
- Every use case takes an `&Actor` and a `<Action>Command` (or `<Action>Query` for reads) and returns a `<Action>Output`; responses serialize the output, never a `<Name>Model`. Authorization is decided in the use case (report someone else's aggregate as `NotFound`). Reads go through query ports returning summaries, not domain entities.
- Aggregates get their identity from the `IdGenerator` port (UUIDv7) before storage, carry a `version`, and are saved with an optimistic check (`ApplicationError::Conflict` → `409`). Commands that change an aggregate accept `expected_version`.
- Writes run inside `UnitOfWork`; events go through an `EventPublisher` that stores them in the outbox in the same transaction. Never dispatch framework events or jobs straight from a use case; deliver them from the context's `deliver` function.
- Events other contexts may read are versioned types in `infrastructure::<context>::integration` (`UserRemovedV1`, implementing `outbox::IntegrationEvent`); readers match `(event_type, event_version)`. Change a version only compatibly, or add the next one beside it, and list it under "Published events" in `docs/context-map.md`.
- A context reacts to another's events in its `consumers.rs` (anticorruption layer): read the payload with its own type, then dispatch a job that runs one of its use cases as `Actor::system()` inside `inbox::once(consumer, message_id, ..)`. Never import the publishing context.
- Domain errors implement `DomainRule` with a stable `code` (`<context>.<rule>`) and a `RuleKind`; never change a published code. Use the `Clock` port instead of reading the time in the core.
- Contexts never import each other: share data by id and by events. New terms go to `docs/glossary.md`, new contexts to `docs/context-map.md`, new decisions to an ADR from `docs/adr/template.md`.
- Name framework models `<Name>Model` (e.g. `UserModel`) and keep the domain entity's plain name (`User`). Import models from `infrastructure`; there is no `src/models`.
- Annotate every `/api` handler with `#[utoipa::path]`, giving it a unique `operation_id = "<resource>.<action>"` (handlers share names like `store`, and Swagger UI mixes up operations with the same id); laravel extractors are not inferred, so declare params, body and responses, including 401/422; then list it in its context's `Api` (`src/http/handlers/api/<context>/mod.rs`), or in `ApiDoc` for the edge's own routes. Derive `ToSchema` on outputs and inputs; give `laravel::hash::Password` fields `#[schema(value_type = String, format = Password)]`. `tests/openapi.rs` fails when routes and the document diverge.
- `src/app.rs` must call `services.discover("infrastructure")`, or the framework ignores the listeners, jobs and services declared there. `tests/infrastructure_discovery.rs` and `tests/architecture.rs` (transitive dependencies via `cargo metadata`, context isolation) guard these boundaries.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
