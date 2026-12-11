# OpenWeb Editor

**Um editor visual de sites, open source, construído em Rust e Slint.**

OpenWeb Editor é um aplicativo desktop multiplataforma para criar páginas web visualmente.

## Estado do projeto

🚧 Em desenvolvimento — primeira fundação do aplicativo.

## Para quem vai usar

A versão distribuída será um aplicativo pronto para abrir. O usuário final **não precisará instalar Rust, Cargo, Slint, Node.js ou ferramentas de desenvolvimento**.

Os compiladores e empacotadores serão usados somente no processo de desenvolvimento e na geração dos instaladores.

### Downloads planejados

| Sistema | Formato |
|---|---|
| Windows | Instalador `.exe` (NSIS) |
| Linux | AppImage e pacote `.deb` |
| macOS | `.dmg` |

Os pacotes serão gerados em máquinas de integração contínua separadas para cada sistema. A primeira configuração de empacotamento está em `Packager.toml` e `.github/workflows/build.yml`.

**Nota sobre Linux:** o AppImage reúne o aplicativo e boa parte das bibliotecas necessárias, mas bibliotecas fundamentais fornecidas pela própria distribuição Linux ainda podem ser exigidas pelo sistema.

## Tecnologias

- [Rust](https://www.rust-lang.org/) — núcleo e lógica.
- [Slint](https://slint.dev/) — interface gráfica nativa.
- [Serde](https://serde.rs/) — serialização dos projetos.

O código-fonte do aplicativo não usa React, TypeScript ou JavaScript. JavaScript poderá fazer parte dos sites exportados pelo editor.

## Desenvolvimento

Para compilar a partir do código-fonte, desenvolvedores precisam instalar Rust estável e as dependências nativas exigidas pelo Slint no sistema operacional.

```bash
cargo run
```

Compilação otimizada:

```bash
cargo build --release
```

Essas etapas são para desenvolvimento; **não são necessárias para quem baixar uma versão pronta**.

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
