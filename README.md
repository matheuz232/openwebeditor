# OpenWeb Editor

**Editor visual de sites, open source, construído em Rust e Slint.**

OpenWeb Editor é um aplicativo desktop multiplataforma para criar páginas web visualmente, organizar conteúdo e exportar sites estáticos.

> **Versão em preparação:** 0.1.0 Early Access. O código e os recursos estão em desenvolvimento ativo. Build, testes automatizados e instaladores ainda precisam passar pela validação de lançamento; esta versão ainda não foi publicada como release.

## Preparação da versão 0.1.0

A primeira versão pública está sendo preparada como **Early Access / Preview**, não como versão estável. Consulte [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) para acompanhar os bloqueadores e a matriz de validação, e [CHANGELOG.md](CHANGELOG.md) para o rascunho das notas de versão.

**Licença do código-fonte do projeto:** MIT OR Apache-2.0 (licenciamento duplo). Você pode escolher aplicar os termos da [MIT](LICENSE-MIT) ou da [Apache License 2.0](LICENSE-APACHE). O campo `license` do Cargo.toml declara a mesma expressão SPDX. Essa declaração cobre os arquivos próprios do projeto, não substitui as licenças de dependências ou materiais de terceiros. Em particular, o framework Slint possui termos próprios (GPLv3, licença royalty-free ou comercial); a distribuição do aplicativo deve cumprir uma dessas opções. Consulte [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) antes de redistribuir.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev/)

## Recursos implementados no código-fonte

### Edição visual
- Painel de ferramentas com títulos, parágrafos, botões, seções, links, imagens, divisores, espaçadores, listas e containers.
- Arrastar elementos da paleta para o canvas.
- Importar imagens por diálogo nativo, copiá-las para a pasta de assets e reutilizá-las na biblioteca do projeto.
- O arrastar arquivos do sistema operacional para o app depende do suporte externo de drag-and-drop do backend Slint; por enquanto, use o seletor de arquivos.
- Seleção individual e múltipla pela lista de camadas, seleção de intervalo entre a camada âncora e o destino, seleção de todos os elementos visíveis e limpeza da seleção.
- Canvas em posicionamento livre: os elementos são renderizados pelas coordenadas X/Y persistidas no projeto.
- Arrastar elementos diretamente no canvas; elementos selecionados em conjunto se movem como um grupo.
- Encaixe configurável em grade de 8, 16 ou 32 px durante movimento e redimensionamento, com opção para desativar o snap.
- Aplicar em lote a aparência do elemento ativo aos demais selecionados: cores, tipografia, espaçamentos, filtros e sombras, preservando posição e dimensões individuais.
- Alças visuais para redimensionar largura e altura diretamente no canvas.
- Alinhamento de grupos à esquerda, centro, direita, topo e base, além de distribuição horizontal e vertical.
- Mover grupos por controles direcionais; duplicar e excluir seleções múltiplas.
- Command Menu pesquisável (Ctrl+K) com execução de ações nativas para criar elementos/páginas, salvar, exportar, navegar no histórico, ajustar tema e abrir ferramentas.
- Painéis laterais redimensionáveis por divisórias arrastáveis, com limites de largura para preservar a área de trabalho.
- Busca de camadas por nome e ações rápidas para selecionar, selecionar intervalo, alternar visibilidade, bloquear, duplicar e excluir cada elemento.
- Campo de renomeação da camada selecionada diretamente no painel de camadas.
- Reorganização hierárquica: arrastar camadas pela alça ⠿ para reordenar irmãos ou soltá-las em containers, mover uma camada ou um conjunto de camadas para dentro de um container, retirar camadas do grupo, recolher/expandir grupos e reordenar grupos inteiros sem separar os descendentes.
- Ao mover uma seleção que contém um grupo e seus próprios filhos, apenas as raízes selecionadas são reparentadas; a estrutura interna dos grupos é preservada.
- Atalhos para subir/descer camadas (Ctrl+Shift+↑/↓), agrupar seleção (Ctrl+Shift+G) e desagrupar (Ctrl+Shift+U).
- Editar conteúdo, links, cores, fundo, família tipográfica, tamanho, negrito, itálico e alinhamento.
- Ajustar largura, altura, margem, padding e raio de borda, com prévia de dimensões de imagem.
- Ocultar/mostrar, duplicar, excluir e reordenar elementos.
- Coordenadas e dimensões persistidas no arquivo .owe e aplicadas na exportação CSS.
- Atalhos de seleção Ctrl+A e Ctrl+Shift+A; Ctrl+D e Delete respeitam seleção múltipla. Ctrl+Shift+↑/↓ reorganiza a camada selecionada.
- Pré-visualização de texto, imagens e estilos no canvas.

### Componentes reutilizáveis vinculados
- Crie um componente a partir de um ou vários elementos selecionados usando o Command Menu: **Criar componente reutilizável da seleção**.
- Insira instâncias vinculadas diretamente pela área de componentes na barra lateral ou pelo Command Menu.
- A biblioteca de componentes é salva dentro do projeto .owe e sobrevive ao fechamento/reabertura.
- Alterações no conteúdo, links, visibilidade e estilos do elemento selecionado são sincronizadas com as demais instâncias durante o autosave.
- A posição X/Y permanece independente em cada instância, permitindo reutilizar o mesmo componente em diferentes regiões e páginas.
- A biblioteca visual permite selecionar, inserir, renomear e excluir componentes; excluir a definição preserva instâncias existentes como elementos independentes.

### Containers, Flexbox e CSS Grid
- Agrupe elementos selecionados em um container hierárquico pelo inspetor.
- Configure containers com Flexbox em linha/coluna ou CSS Grid com 1 a 12 colunas.
- Ajuste o espaçamento (gap) entre os itens.
- A hierarquia é persistida no projeto .owe e exportada como HTML aninhado, com estilos Flexbox/Grid reais.
- Na exportação mobile, containers passam automaticamente para uma coluna para evitar overflow.
- O canvas de edição ainda usa as coordenadas visuais existentes; a reordenação e o reflow Flex/Grid em tempo real no canvas, assim como breakpoints independentes por elemento, permanecem em desenvolvimento.

### Biblioteca nativa de blocos
- Dez seções prontas: Hero, recursos, indicadores, depoimentos, planos, FAQ, chamada para ação, contato, newsletter e rodapé.
- Cada preset é composto por elementos nativos do formato .owe; pode ser editado, movido, redimensionado, duplicado, excluído e exportado como qualquer outro elemento.
- Inserção pelo Command Menu (Ctrl+K), com histórico de desfazer/refazer e autosave.
- Os presets são modelos iniciais editáveis, não dependem de runtime JavaScript externo nem incorporam o código de GrapesJS, Penpot ou OpenPage.

### Projetos
- Projetos com múltiplas páginas e URLs/slug exclusivos.
- Criar, abrir, salvar e salvar como.
- Salvamento automático e recuperação ao iniciar.
- Histórico de desfazer/refazer em memória e atalhos de teclado (Ctrl+Z/Ctrl+Y, Ctrl+S, Ctrl+O, Ctrl+N, Ctrl+D, Ctrl+K e Delete).
- Backups automáticos antes de sobrescrever um arquivo salvo.
- Migração de arquivos JSON do formato inicial para o novo formato .owe; versões futuras do schema são recusadas para evitar sobrescrita destrutiva por uma versão antiga.
- Assets importados copiados para a pasta assets do projeto.

### Design, temas e exportação
- Inspetor de efeitos visuais com pilha de filtros CSS, modos de mesclagem, sombra de camada e sombra de texto; propriedades persistidas por elemento e exportadas para CSS.
- Catálogo pesquisado de filtros CSS/SVG, shaders GPU, efeitos fotográficos, camadas e ferramentas vetoriais em `VISUAL_EFFECTS_CATALOG.md`. O catálogo também identifica o que ainda é roadmap.
- Central de configurações com oito paletas: Midnight, Daylight, Aurora, Ocean, Sunset, Forest, Lavender e Rose.
- Tema escolhido salvo nas configurações do projeto e aplicado à interface em tempo real.
- Preferência para ativar/desativar animações; transições de hover, seleção, tema e inspetor respeitam essa configuração.
- Pré-visualização Desktop, Tablet e Mobile.
- Campos para CSS e JavaScript personalizados.
- Exportação de múltiplas páginas em HTML, CSS e JavaScript responsivos.
- Cópia dos assets do projeto para a pasta exportada.
- Biblioteca visual de componentes reutilizáveis na barra lateral: selecionar, inserir, renomear e excluir.
- Instâncias inseridas permanecem vinculadas ao componente; excluir o componente da biblioteca preserva as instâncias existentes como elementos independentes.
- Componentes e instâncias são salvos dentro do arquivo de projeto.
- Sanitização de links, atributos e valores CSS; nomes de arquivos exportados são normalizados para impedir traversal e colisões, e a renderização recupera elementos com hierarquia inválida.

### Code Studio integrado
- Janela de edição manual de código, sem depender do Visual Studio Code.
- Abrir arquivo individual ou pasta de trabalho.
- Explorador de arquivos de texto com navegação por pastas.
- Editar e salvar HTML, CSS, JavaScript, TypeScript, JSON, Markdown, Rust e outros formatos de texto.
- Limite de 500 arquivos e profundidade de cinco níveis no explorador; pastas de dependências e build são ignoradas.
- O Code Studio inicial é um editor de texto integrado: realce sintático, autocomplete, LSP, terminal, depurador, Git visual e extensões ainda são etapas futuras.
### Extensões
- Sistema de plugins locais declarativos via plugin.json, com metadados e compatibilidade de API.
- Gerenciador nativo de plugins com inventário, diagnósticos, instalação de uma pasta local e recarga do catálogo.
- Validação de IDs, tipos de ação, versão mínima, limite de manifesto, limite de ações e tamanho de campos.
- Detecção de IDs duplicados e manifestos inválidos; extensões desativadas permanecem no inventário sem registrar ações.
- Instalação copia arquivos regulares para a pasta de dados do usuário e bloqueia links simbólicos.
- Plugins podem oferecer ações para inserir elementos ou acrescentar CSS/JavaScript ao projeto.
- Pacote de exemplo em plugins/openweb-starter-pack/.
- Plugins não executam binários nem código arbitrário durante a descoberta.
- Assinatura de pacotes, marketplace remoto, permissões efetivas e runtime WASM ainda não estão implementados; consulte PLUGIN_PLATFORM.md.

## Expansão do software principal 10K+

- O foco do roadmap são funcionalidades nativas do editor, não plugins.
- O catálogo combina 32 módulos do software, 16 capacidades e 20 fluxos de trabalho, gerando 10.240 blueprints de recursos nativos.
- São propostas de backlog, não funcionalidades já entregues. Gere o catálogo com `python3 tools/generate_feature_catalog.py --output feature-catalog/core-features.json`.
- O gerenciador de plugins permanece como recurso opcional e secundário.

## Tecnologias

- Rust — núcleo, modelo de projeto, edição, histórico, arquivos e exportação.
- Slint — interface gráfica nativa, canvas e animações.
- Serde e JSON — persistência dos projetos e manifests.
- SVG — identidade visual e ícones vetoriais.
- rfd — diálogos nativos para abrir/salvar arquivos e importar assets.

O aplicativo principal não depende de React, TypeScript, Node.js ou de um navegador externo para executar. JavaScript é opcional no site que o usuário estiver construindo. **Exceção importante:** a ferramenta de remoção de fundo com IA atualmente exige Python 3.10+, pacotes adicionais e download inicial dos pesos dos modelos; veja BACKGROUND_REMOVAL.md. Portanto, essa funcionalidade ainda não está empacotada como experiência totalmente independente.

## Para quem vai usar

A versão distribuída será um aplicativo pronto para abrir. O usuário final **não precisará instalar Rust, Cargo, Slint, Node.js ou ferramentas de desenvolvimento**.

Os compiladores e empacotadores serão usados somente no processo de desenvolvimento e na geração dos instaladores.

| Sistema | Formato planejado |
|---|---|
| Windows | Instalador .exe (NSIS) |
| Linux | AppImage e pacote .deb |
| macOS | .dmg |

O empacotamento usa [`Packager.toml`](Packager.toml) e o workflow `.github/workflows/build.yml`, que seleciona NSIS no Windows, AppImage + DEB no Linux e DMG no macOS. A configuração ainda precisa ser validada por uma execução real em cada runner antes de publicar instaladores.

**Nota sobre Linux:** o AppImage reúne o aplicativo e boa parte das bibliotecas necessárias, mas bibliotecas fundamentais fornecidas pela própria distribuição Linux ainda podem ser exigidas pelo sistema.

## Desenvolvimento

Para compilar a partir do código-fonte, desenvolvedores precisam instalar Rust estável e as dependências nativas exigidas pelo Slint e pelos diálogos nativos no sistema operacional.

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
src/        Núcleo Rust, projetos, editor, plugins e exportação
ui/         Interface declarativa Slint
assets/     Recursos visuais e ícones
themes/     Tokens dos temas
plugins/    Pacotes de extensões locais
```

## Documentação e governança

- Preparação e critérios da versão 0.1.0: RELEASE_CHECKLIST.md
- Histórico de alterações: CHANGELOG.md
- Como contribuir: CONTRIBUTING.md
- Política de segurança e reporte responsável: SECURITY.md
- Modelos para relatar bugs e sugerir melhorias: .github/ISSUE_TEMPLATE/
- Removedor de fundo com IA local baseado em BiRefNet, com variantes Geral/Retrato/Lite, refinamento de bordas, restauração não destrutiva e pincéis manuais para editar a máscara: BACKGROUND_REMOVAL.md
- Catálogo de filtros, shaders, efeitos de camada e ferramentas vetoriais: VISUAL_EFFECTS_CATALOG.md
- Sistema de design: DESIGN_SYSTEM.md
- Formato dos plugins: plugins/README.md
- Schema JSON dos plugins: plugins/plugin.schema.json
- Arquitetura da plataforma: PLUGIN_PLATFORM.md
- Roadmap de funcionalidades nativas: ROADMAP_72_FEATURES.md
- Catálogo de temas: themes/catalog.json
- Tema Midnight: themes/midnight.json
- Tema Daylight: themes/daylight.json
- Registro de paletas Rust: src/theme.rs

## Limitações e próximos passos

As mudanças recentes do Command Menu e dos painéis foram adicionadas ao código, mas ainda precisam de compilação e validação em execução. Entre os próximos aprimoramentos estão:
- Validar e refinar o comportamento do canvas livre e das alças de redimensionamento em diferentes resoluções.
- Edição de nomes e URLs das páginas, gerenciamento visual avançado de assets.
- Mais controles de layout e responsividade por breakpoint.
- Controles responsivos independentes por breakpoint (Desktop, Tablet e Mobile).
- Code Studio avançado com realce sintático, abas, busca, autocomplete e integração de ferramentas.
- Atalhos de teclado, preferências globais e acessibilidade.
- Revisão contínua de segurança, integridade dos arquivos de projeto, recuperação e compatibilidade entre versões.
- Pré-visualização dos filtros e shaders em tempo real no canvas; nesta etapa os novos efeitos são configurados no inspetor e aplicados na exportação HTML/CSS.
- Renderizador WebGL/GLSL e editor visual de pipelines SVG para efeitos avançados.
- Ajuste final das paletas a partir das imagens de referência e validação visual.
- Validação dos instaladores Windows, Linux e macOS em CI.

## Licença

O OpenWeb Editor é distribuído sob licenciamento duplo **MIT OR Apache-2.0**. Consulte [`LICENSE`](LICENSE), [`LICENSE-MIT`](LICENSE-MIT) e [`LICENSE-APACHE`](LICENSE-APACHE). Dependências, modelos, fontes, ícones e outros materiais de terceiros podem ter termos próprios; verifique os avisos correspondentes antes de redistribuir.
