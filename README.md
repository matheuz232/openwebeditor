# OpenWeb Editor

**Um editor visual de sites, open source, construído em Rust e Slint.**

OpenWeb Editor é um aplicativo desktop multiplataforma para criar páginas web visualmente.

## Estado do projeto

🚧 Em desenvolvimento — fundação do aplicativo e primeira evolução visual em andamento.

## Interface e identidade visual

A interface está sendo construída com uma identidade própria: tema escuro grafite, acentos índigo, painéis de ferramentas, canvas central, inspetor lateral e barra de status.

- [Sistema de design](DESIGN_SYSTEM.md)
- Tema escuro: [themes/midnight.json](themes/midnight.json)
- Tema claro: [themes/daylight.json](themes/daylight.json)
- Ícones SVG: [assets/icons](assets/icons)

A tela atual inclui alternância visual Desktop/Tablet/Mobile e recolhimento do inspetor. A biblioteca de assets e parte do inspetor ainda são estruturas visuais; seleção real, drag-and-drop, redimensionamento, controles de estilo e troca completa de temas ainda precisam ser conectados à lógica Rust.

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
- [Slint](https://slint.dev/) — interface gráfica nativa e animações.
- [Serde](https://serde.rs/) — serialização dos projetos.
- SVG — identidade visual e ícones vetoriais.
- JSON — tokens de tema e configurações.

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
assets/     Recursos visuais e ícones
themes/     Tokens de tema
```

## Próximas etapas

1. Canvas com seleção e movimentação de elementos.
2. Redimensionamento e painel de propriedades funcional.
3. Histórico de desfazer/refazer.
4. Gerenciador de páginas e assets.
5. Pré-visualização responsiva real.
6. Exportação completa de projetos web.
7. Alternância de temas conectada às configurações.

## Licença

A licença ainda será definida pelos mantenedores.
