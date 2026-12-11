# OpenWeb Editor

**Um editor visual de sites, open source, construído em Rust e Slint.**

OpenWeb Editor é um aplicativo desktop multiplataforma para criar páginas web visualmente, sem precisar escrever código para cada elemento.

## Estado do projeto

🚧 Em desenvolvimento — primeira fundação do aplicativo.

Esta primeira etapa estabelece:
- Interface desktop nativa com Slint.
- Núcleo e lógica em Rust.
- Modelo de documento serializável em JSON.
- Inserção de títulos, parágrafos, botões e seções.
- Exportação inicial para HTML e CSS.
- Salvamento local do projeto.

## Tecnologias

- [Rust](https://www.rust-lang.org/)
- [Slint](https://slint.dev/)
- [Serde](https://serde.rs/) para serialização JSON

O código do aplicativo não usa React, TypeScript ou JavaScript. JavaScript poderá aparecer apenas nos sites exportados futuramente, quando necessário.

## Requisitos

- Rust estável e Cargo.
- Dependências de desenvolvimento do Slint para seu sistema operacional.

Instale o Rust por meio de [rustup](https://rustup.rs/).

## Executar

```bash
cargo run
```

## Compilar

```bash
cargo build --release
```

## Estrutura

```text
src/        Núcleo Rust
ui/         Interface declarativa Slint
assets/     Recursos visuais
```

## Próximas etapas

1. Canvas com seleção e movimentação de elementos.
2. Redimensionamento e painel de propriedades.
3. Histórico de desfazer/refazer.
4. Gerenciador de páginas e assets.
5. Pré-visualização responsiva.
6. Exportação completa de projetos web.

## Licença

A licença ainda será definida pelos mantenedores.
