# OpenWeb Editor

**Editor visual de sites, open source, construído em Rust e Slint.**

OpenWeb Editor é um aplicativo desktop multiplataforma para criar páginas web visualmente, organizar conteúdo e exportar sites estáticos.

> Estado: desenvolvimento ativo. A interface e o núcleo funcional estão sendo ampliados; a compilação integrada e a validação multiplataforma ainda precisam ser executadas.

## Recursos implementados no código-fonte

### Edição visual
- Painel de ferramentas com títulos, parágrafos, botões, seções, links, imagens, divisores, espaçadores, listas e containers.
- Arrastar elementos da paleta para o canvas.
- Importar imagens por diálogo nativo, copiá-las para a pasta de assets e reutilizá-las na biblioteca do projeto.
- O arrastar arquivos do sistema operacional para o app depende do suporte externo de drag-and-drop do backend Slint; por enquanto, use o seletor de arquivos.
- Seleção de elementos pelo canvas ou pela lista de camadas.
- Editar conteúdo, links, cores, fundo, família tipográfica, tamanho, negrito, itálico e alinhamento.
- Ajustar largura, altura, margem, padding e raio de borda, com prévia de dimensões de imagem.
- Ocultar/mostrar, duplicar, excluir e reordenar elementos.
- Pré-visualização de texto, imagens e estilos no canvas.

### Projetos
- Projetos com múltiplas páginas e URLs/slug exclusivos.
- Criar, abrir, salvar e salvar como.
- Salvamento automático e recuperação ao iniciar.
- Histórico de desfazer/refazer em memória e atalhos de teclado (Ctrl+Z/Ctrl+Y, Ctrl+S, Ctrl+O, Ctrl+N, Ctrl+D e Delete).
- Backups automáticos antes de sobrescrever um arquivo salvo.
- Migração de arquivos JSON do formato inicial para o novo formato .owe.
- Assets importados copiados para a pasta assets do projeto.

### Design e exportação
- Tema escuro e claro.
- Animações de hover, seleção e transição do inspetor.
- Pré-visualização Desktop, Tablet e Mobile.
- Campos para CSS e JavaScript personalizados.
- Exportação de múltiplas páginas em HTML, CSS e JavaScript responsivos.
- Cópia dos assets do projeto para a pasta exportada.
- Sanitização básica de links, atributos e valores CSS gerados.

### Extensões
- Sistema de plugins locais declarativos via plugin.json.
- Plugins podem oferecer ações para inserir elementos ou acrescentar CSS/JavaScript ao projeto.
- Pacote de exemplo em plugins/openweb-starter-pack/.
- Plugins não executam binários nem código arbitrário durante a descoberta.

## Tecnologias

- Rust — núcleo, modelo de projeto, edição, histórico, arquivos e exportação.
- Slint — interface gráfica nativa, canvas e animações.
- Serde e JSON — persistência dos projetos e manifests.
- SVG — identidade visual e ícones vetoriais.
- rfd — diálogos nativos para abrir/salvar arquivos e importar assets.

O aplicativo não depende de React, TypeScript, Node.js ou de um navegador externo para executar. JavaScript é opcional no site que o usuário estiver construindo.

## Para quem vai usar

A versão distribuída será um aplicativo pronto para abrir. O usuário final **não precisará instalar Rust, Cargo, Slint, Node.js ou ferramentas de desenvolvimento**.

Os compiladores e empacotadores serão usados somente no processo de desenvolvimento e na geração dos instaladores.

| Sistema | Formato planejado |
|---|---|
| Windows | Instalador .exe (NSIS) |
| Linux | AppImage e pacote .deb |
| macOS | .dmg |

O workflow de empacotamento está em .github/workflows/build.yml. Ainda precisa ser executado com sucesso antes de publicar instaladores.

**Nota sobre Linux:** o AppImage reúne o aplicativo e boa parte das bibliotecas necessárias, mas bibliotecas fundamentais fornecidas pela própria distribuição Linux ainda podem ser exigidas pelo sistema.

## Desenvolvimento

Para compilar a partir do código-fonte, desenvolvedores precisam instalar Rust estável e as dependências nativas exigidas pelo Slint e pelos diálogos nativos no sistema operacional.

\`\`\`bash
cargo run
\`\`\`

Compilação otimizada:

\`\`\`bash
cargo build --release
\`\`\`

Essas etapas são para desenvolvimento; **não são necessárias para quem baixar uma versão pronta**.

## Estrutura

\`\`\`text
src/        Núcleo Rust, projetos, editor, plugins e exportação
ui/         Interface declarativa Slint
assets/     Recursos visuais e ícones
themes/     Tokens dos temas
plugins/    Pacotes de extensões locais
\`\`\`

## Documentação

- Sistema de design: DESIGN_SYSTEM.md
- Formato dos plugins: plugins/README.md
- Tema Midnight: themes/midnight.json
- Tema Daylight: themes/daylight.json

## Limitações e próximos passos

A primeira implementação funcional ainda precisa de uma rodada de compilação, correções e testes. Entre os próximos aprimoramentos estão:
- Ajuste fino do arrastar/soltar e redimensionamento direto com alças no canvas.
- Edição de nomes e URLs das páginas, gerenciamento visual avançado de assets.
- Mais controles de layout e responsividade por breakpoint.
- Atalhos de teclado, preferências persistentes e acessibilidade.
- Validação dos instaladores Windows, Linux e macOS em CI.

## Licença

A licença ainda será definida pelos mantenedores.
