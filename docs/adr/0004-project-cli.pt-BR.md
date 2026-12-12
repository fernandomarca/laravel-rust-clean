# ADR 0004 — Uma CLI independente cria projetos e gera módulos nesta arquitetura

- **Status:** aceita
- **Data:** 2026-12-11
- 🇺🇸 [English version](0004-project-cli.md)
- Complementa a [ADR 0002](0002-ddd-tactical-patterns.pt-BR.md) e a [ADR 0003](0003-integration-between-contexts.pt-BR.md)

## Contexto

O `laravel make:module` criava o esqueleto de um agregado nas quatro camadas e provou seu valor,
mas, como comando da aplicação, tinha limites:

- Rodava dentro da aplicação, então a aplicação inteira compilava antes de qualquer arquivo ser
  escrito, e um projeto que não compilava não podia ganhar módulos.
- Ia junto no binário de produção.
- Achava onde inserir código procurando linhas do fonte; o rustfmt quebrou uma dessas linhas e o
  comando passou a falhar em qualquer projeto, sem ninguém perceber, porque o teste usava o layout
  antigo.
- O `laravel new` só cria projetos a partir do skeleton oficial; nada cria um projeto nesta
  arquitetura, então todo projeto novo começa copiando este repositório e apagando os exemplos.

O NestJS mostra a experiência que queremos: uma CLI que cria o projeto (`nest new`) e o faz
crescer uma peça por vez (`nest generate module|resource|...`).

## Decisão

1. **Uma CLI independente**, o crate `cli/` deste workspace (binário `lrc`, nome provisório:
   confira a política de marca da Laravel antes de publicar). Ela só edita arquivos e nunca
   depende de `laravel-rust`, o que o `tests/architecture.rs` verifica.
2. **Construída em cinco passos**, cada um utilizável sozinho:
   1. Tirar os geradores da aplicação: `lrc generate context` e `lrc generate aggregate`
      (apelido `g`), no lugar do `laravel make:module`.
   2. `lrc new <nome>`: um projeto com toda a fundação (shared kernel, portas, outbox, inbox,
      borda HTTP, testes de guarda, CI, Dockerfile, ADRs) e o contexto **`identity`** como módulo
      base, já que o `Actor` da borda HTTP e a autenticação dependem de usuários. Nenhum outro
      módulo.
   3. `lrc g use-case` e `lrc g resource` (handlers da API, rotas, OpenAPI e testes de feature;
      `--inertia` para as páginas).
   4. `lrc g event` (um evento de integração versionado e sua linha no catálogo) e
      `lrc g consumer <contexto> --on <evento>` (camada anticorrupção, job e inbox).
   5. Os geradores também atualizam o glossário e o mapa de contextos.
3. **Marcadores estáveis.** Os geradores inserem código antes de comentários marcadores como
   `// lrc:contexts` e `// lrc:deliver`, nunca procurando código, e falham com uma mensagem clara
   quando falta um marcador. O layout favorece a geração: acrescentar algo é acrescentar um
   arquivo e uma linha.
4. **Seguro por padrão.** Um gerador planeja todas as mudanças antes de escrever; recusa
   sobrescrever, o `--dry-run` lista as mudanças sem escrever, e o rustfmt formata o que foi
   escrito.
5. **Testado de ponta a ponta.** Testes unitários rodam os geradores num fixture mínimo; um teste
   de ponta a ponta copia este repositório, roda os geradores e compila o resultado
   (`cargo test -p lrc -- --ignored`, também na CI).
6. **Bibliotecas**, as mesmas do framework sempre que possível: `clap` (derive) para os comandos,
   `heck` para os nomes e, conforme os passos precisarem, `cliclack` para perguntas, `minijinja`
   para templates, `toml_edit`, `include_dir` (o template do projeto dentro do binário, para o
   `new` funcionar offline e na versão da CLI) e `insta` para snapshots.
7. **Versão do template.** A partir do passo 2, os projetos gerados registram a versão do
   template com que nasceram, para a CLI gerar código compatível ou explicar o que mudou.
8. **Uma única fonte para o template.** O `lrc new` copia este repositório: os arquivos listados
   em `cli/template.manifest` (uma lista de inclusão, então arquivos de exemplo novos ficam de fora
   sozinhos), sem as linhas entre os comentários marcadores de exclusão nos arquivos compartilhados,
   mais `cli/templates/project/`. O build script da CLI monta o template dentro do binário e falha
   se o vocabulário do exemplo vazar; o `lrc new` depois atualiza offline as entradas do próprio
   projeto no `Cargo.lock` e formata o código.

## Consequências

- O scaffolding é instantâneo e funciona num projeto que não compila; o binário da aplicação não
  o carrega mais.
- O `laravel make:module` deixa de existir: use `lrc g aggregate <agregado> --context <contexto>`.
- Os marcadores passam a fazer parte do layout: remover um desliga o gerador que depende dele.
- Este repositório continua sendo a referência legível; a CLI é o jeito de começar projetos novos
  na mesma arquitetura.

## Alternativas consideradas

- **Manter os geradores como comandos da aplicação:** lentos, impossíveis com o build quebrado e
  levados para produção.
- **Um pacote registrando comandos `make:*` na aplicação:** as mesmas desvantagens, e não cria
  projetos.
- **Contribuir os geradores para o framework:** opinativos demais para o skeleton oficial; vale
  discutir quando a CLI estiver estável.
- **Editar Rust com `syn`:** preciso, mas descarta comentários e formatação.
