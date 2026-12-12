# {{project}}

🇺🇸 [English version](README.md)

Uma aplicação [Laravel for Rust](https://laravel.com/rust/docs) cujas regras de negócio vivem num
núcleo de Clean Architecture e DDD (`core/`), criada com `lrc new` a partir da referência
{{reference}}. Começa com a fundação e um bounded context, `identity`
(usuários, papéis, login); acrescente seus contextos um de cada vez.

Leia [`docs/adr/`](docs/adr) para as decisões por trás do layout, [`docs/context-map.pt-BR.md`](docs/context-map.pt-BR.md)
e [`docs/glossary.pt-BR.md`](docs/glossary.pt-BR.md) para o seu domínio, e o [`AGENTS.md`](AGENTS.md) para as convenções.

## Primeiros passos

Requisitos: Rust 1.99+, Node.js 22+, Docker (ou seus próprios PostgreSQL e Redis) e, opcionalmente,
a [CLI do Laravel](https://laravel.com/rust/docs/installation) (sem ela, use `cargo run -- <comando>`).

```shell
docker compose up -d        # PostgreSQL na 5432, Redis na 6379
laravel key:generate        # cria o .env a partir do .env.example com um APP_KEY novo
npm install
laravel migrate
laravel db:seed             # membros de exemplo, mais o admin test@example.com / password
laravel dev                 # servidor web, worker da fila e Vite
```

Abra <http://localhost:8000/login> e entre com `test@example.com` / `password`. Rode
`laravel schedule:work` em outro terminal para reenviar mensagens do outbox que ficaram para trás.

> A senha do seed e as credenciais do `compose.yaml` são só para desenvolvimento local.

## Fazendo a aplicação crescer

```shell
lrc g context billing                        # um bounded context em cada crate do núcleo
lrc g aggregate invoice --context billing    # um agregado, seu caso de uso, adaptadores e migration
lrc g aggregate invoice -c billing --dry-run # mostra as mudanças sem escrever
lrc g resource invoice -c billing            # POST/GET /api/invoices: handlers, rotas, OpenAPI, teste
lrc g use-case approve_invoice -c billing    # esqueleto de caso de uso (`--query` para leitura)
```

Depois rode `laravel migrate`, crie um contrato para o novo repositório e registre os termos novos
no glossário e no mapa de contextos. Os geradores inserem código antes de comentários `// lrc:<nome>`: mantenha-os.

## Testes

```shell
cargo test -p domain -p application   # o núcleo: milissegundos, sem banco
cargo test --workspace                # tudo (precisa do PostgreSQL)
cargo clippy --workspace --all-targets -- -D warnings
npm run types:check && npm run check
```

## Antes de ir para produção

- Troque todas as credenciais de desenvolvimento (`compose.yaml`, usuários do seed); mantenha segredos fora do repositório.
- Sirva por HTTPS e restrinja o CORS em `src/config/cors.rs`.
- `laravel reverb:start` é servidor de desenvolvimento: aponte as `REVERB_*` para um serviço WebSocket
  compatível com o protocolo Pusher, ou defina `BROADCAST_CONNECTION=log`.
- Crie alerta para mensagens do outbox postas de lado (`outbox_messages.failed_at IS NOT NULL`); o
  `laravel outbox:retry` as envia de novo.
- Gere a imagem com `docker build .` e rode um container por processo: servidor web (sem comando),
  `queue:work` e `schedule:work`, mais `migrate --force` uma vez por deploy.
