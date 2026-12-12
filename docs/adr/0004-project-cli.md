# ADR 0004 — A standalone CLI creates projects and generates modules in this architecture

- **Status:** accepted
- **Date:** 2026-12-11
- 🇧🇷 [Versão em português](0004-project-cli.pt-BR.md)
- Builds on [ADR 0002](0002-ddd-tactical-patterns.md) and [ADR 0003](0003-integration-between-contexts.md)

## Context

`laravel make:module` scaffolded an aggregate across the four layers and proved its worth, but as
an application command it had limits:

- It ran inside the application, so the whole application compiled before any file was written,
  and a project that did not compile could not be scaffolded.
- It shipped in the production binary.
- It found where to insert code by matching source lines; rustfmt rewrapped one of those lines
  and the command failed on every project, unnoticed because its test used the old layout.
- `laravel new` creates projects from the official skeleton only; nothing creates a project in
  this architecture, so every new project starts by copying this repository and deleting the
  examples.

NestJS shows the experience we want: one CLI that creates a project (`nest new`) and grows it one
piece at a time (`nest generate module|resource|...`).

## Decision

1. **A standalone CLI**, the `cli/` crate in this workspace (binary `lrc`, provisional name:
   check the Laravel trademark policy before publishing). It edits files only and never depends on
   `laravel-rust`, which `tests/architecture.rs` checks.
2. **Built in five steps**, each usable on its own:
   1. Move the generators out of the application: `lrc generate context` and
      `lrc generate aggregate` (alias `g`), replacing `laravel make:module`.
   2. `lrc new <name>`: a project with the whole foundation (shared kernel, ports, outbox, inbox,
      HTTP edge, guard tests, CI, Dockerfile, ADRs) and the **`identity`** context as its base
      module, since the HTTP edge's `Actor` and authentication rely on users. No other module.
   3. `lrc g use-case` and `lrc g resource` (API handlers, routes, OpenAPI and feature tests;
      `--inertia` for pages).
   4. `lrc g event` (a versioned integration event and its catalog entry) and
      `lrc g consumer <context> --on <event>` (anticorruption layer, job and inbox).
   5. Generators also update the glossary and the context map.
3. **Stable markers.** Generators insert code before marker comments such as `// lrc:contexts`
   and `// lrc:deliver`, never by matching code, and fail with a clear message when a marker is
   missing. The layout favours generation: adding something means adding a file and a line.
4. **Safe by default.** A generator plans every change before writing; it refuses to overwrite,
   `--dry-run` lists the changes without writing, and rustfmt formats what was written.
5. **Tested end to end.** Unit tests run the generators on a minimal fixture; an end-to-end test
   copies this repository, runs the generators and compiles the result (`cargo test -p lrc --
   --ignored`, also in CI).
6. **Libraries**, the ones the framework itself uses where possible: `clap` (derive) for the
   commands, `heck` for names, and, as the steps need them, `cliclack` for prompts, `minijinja`
   for templates, `toml_edit`, `include_dir` (the project template inside the binary, so `new`
   works offline and matches the CLI's version) and `insta` for snapshots.
7. **Template version.** From step 2, generated projects record the template version they were
   created with, so the CLI can generate compatible code or explain what changed.
8. **One source for the template.** `lrc new` copies this repository: the files listed in
   `cli/template.manifest` (an allowlist, so new example files stay out by themselves), without
   the lines between skip marker comments in shared files, plus `cli/templates/project/`. The CLI's
   build script assembles it into the binary and fails when the example's vocabulary would leak;
   `lrc new` then refreshes the project's own `Cargo.lock` entries offline and formats the code.

## Consequences

- Scaffolding is instant and works on a project that does not compile; the application binary
  no longer carries it.
- `laravel make:module` is gone: use `lrc g aggregate <aggregate> --context <context>`.
- Markers become part of the layout: removing one disables the generator that needs it.
- This repository stays the readable reference; the CLI is the way to start new projects in the
  same architecture.

## Alternatives considered

- **Keep generators as application commands:** slow, impossible on a broken build, and shipped to
  production.
- **A package registering `make:*` commands in the application:** the same drawbacks, and it
  cannot create a project.
- **Contributing the generators to the framework:** they are too opinionated for the official
  skeleton; worth discussing once the CLI is stable.
- **Editing Rust with `syn`:** precise, but it drops comments and formatting.
