# {{project}}

🇧🇷 [Leia em português](README.pt-BR.md)

A [Laravel for Rust](https://laravel.com/rust/docs) application whose business rules live in a
Clean Architecture and DDD core (`core/`), created with `lrc new` from the
{{reference}} reference. It starts with the foundation and one bounded
context, `identity` (users, roles, sign-in); add your own contexts one at a time.

Read [`docs/adr/`](docs/adr) for the decisions behind the layout, [`docs/context-map.md`](docs/context-map.md)
and [`docs/glossary.md`](docs/glossary.md) for your domain, and [`AGENTS.md`](AGENTS.md) for the conventions.

## Getting started

Requirements: Rust 1.99+, Node.js 22+, Docker (or your own PostgreSQL and Redis), and optionally the
[Laravel CLI](https://laravel.com/rust/docs/installation) (otherwise use `cargo run -- <command>`).

```shell
docker compose up -d        # PostgreSQL on 5432, Redis on 6379
laravel key:generate        # creates .env from .env.example with a fresh APP_KEY
npm install
laravel migrate
laravel db:seed             # sample members, plus the admin test@example.com / password
laravel dev                 # web server, queue worker and Vite
```

Open <http://localhost:8000/login> and sign in with `test@example.com` / `password`. Run
`laravel schedule:work` in another terminal to relay outbox messages left behind.

> The seeded password and the credentials in `compose.yaml` are for local development only.

## Growing the application

```shell
lrc g context billing                        # a bounded context in every core crate
lrc g aggregate invoice --context billing    # an aggregate, its use case, adapters and migration
lrc g aggregate invoice -c billing --dry-run # preview without writing
lrc g resource invoice -c billing            # POST/GET /api/invoices: handlers, routes, OpenAPI, test
lrc g use-case approve_invoice -c billing    # a use case skeleton (`--query` for a read)
```

Then run `laravel migrate`, add a contract for the new repository, and record the new terms in the
glossary and the context map.
Generators insert code before `// lrc:<name>` comments: keep them.

## Testing

```shell
cargo test -p domain -p application   # the core: milliseconds, no database
cargo test --workspace                # everything (needs PostgreSQL)
cargo clippy --workspace --all-targets -- -D warnings
npm run types:check && npm run check
```

## Before production

- Replace every development credential (`compose.yaml`, seeded users); keep secrets out of the repository.
- Serve over HTTPS and restrict CORS in `src/config/cors.rs`.
- `laravel reverb:start` is a development server: point `REVERB_*` at a WebSocket service that speaks
  the Pusher protocol, or set `BROADCAST_CONNECTION=log`.
- Alert on set-aside outbox messages (`outbox_messages.failed_at IS NOT NULL`); `laravel outbox:retry`
  sends them again.
- Build with `docker build .` and run one container per process: the web server (no command),
  `queue:work` and `schedule:work`, plus `migrate --force` once per deploy.
