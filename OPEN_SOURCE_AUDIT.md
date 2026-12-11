# Auditoria de referências open source

## Decisão de arquitetura

O OpenWeb Editor mantém Rust + Slint como núcleo e interface desktop. Não será incorporado um segundo editor inteiro baseado em React/TypeScript dentro do aplicativo. Padrões de produto e fluxos de interação são traduzidos para o modelo nativo de documentos .owe.

## Referências avaliadas

| Projeto | Licença identificada no repositório | Melhor contribuição estudada | Decisão |
|---|---|---|---|
| GrapesJS | BSD-3-Clause | Blocos reutilizáveis, componentes, gerenciador de camadas e estilos | Referência de UX e arquitetura. Nenhum código-fonte GrapesJS foi copiado. |
| Penpot | MPL-2.0 | Design tokens, componentes, variantes e bibliotecas | Referência para futuro sistema de design. Não incorporar módulos ClojureScript ao app Rust. |
| DesignCraft | MIT ou Apache-2.0 (dual) | Separação entre documento, geometria, comandos, histórico e renderização em Rust | Referência arquitetural; código não copiado. |
| OpenPage | MIT | JSON como fonte da verdade, presets de blocos e exportação HTML | Padrões de presets e conteúdo estruturado traduzidos para a biblioteca nativa. Código React/TypeScript não foi copiado. |

## Funcionalidade adicionada

A biblioteca nativa de blocos adiciona dez presets: Hero, grade de recursos, indicadores, depoimentos, planos, FAQ, chamada para ação, contato, newsletter e rodapé. Os presets são montados com Element e ElementStyle existentes, então continuam editáveis pelo inspetor, camadas e canvas e são persistidos no arquivo .owe. O Command Menu oferece a inserção e EditorState::add_elements registra o conjunto como uma única operação de histórico.

## Licenças e atribuição

Licenças verificadas nas páginas dos repositórios:
- GrapesJS: https://github.com/GrapesJS/grapesjs
- Penpot: https://github.com/penpot/penpot
- DesignCraft: https://github.com/storytold/designcraft
- OpenPage: https://github.com/buildingopen/openpage

Esta etapa contém código novo do OpenWeb Editor inspirado em padrões gerais de interação e arquitetura. Não contém cópia de arquivos-fonte, marcas, ícones ou assets desses projetos. Se uma etapa futura incorporar código ou assets de terceiros, deverá incluir o arquivo de licença e os avisos aplicáveis, além de revisar licenças transitivas.

## Próximas oportunidades técnicas

1. Biblioteca de componentes com instâncias vinculadas e edição global.
2. Sistema de tokens de design e temas por projeto.
3. Árvore hierárquica com containers aninhados e layout flex/grid.
4. Sistema de comandos/ações desacoplado da interface.
5. Renderizador HTML/CSS com layout responsivo real por breakpoint.

## Validação

As alterações foram gravadas no repositório, mas não foram compiladas nem testadas nesta execução. Execute cargo fmt --check, cargo test e cargo build antes de considerar a integração validada.

## Sistema de componentes vinculados (implementação nativa)

A versão atual do projeto adiciona um registro `Project.components` persistido no formato .owe e metadados de vínculo em cada elemento (`component_id`, `component_instance_id`, `component_part_id`). Um componente pode ser criado a partir da seleção de um ou vários elementos; novas instâncias são inseridas em outra posição/página mantendo as coordenadas locais de cada instância. Durante o autosave, o elemento vinculado selecionado atualiza a definição e propaga conteúdo, link, visibilidade e estilo para as instâncias do mesmo componente, preservando X/Y local.

Limitações desta primeira entrega: o Command Menu insere o componente mais recente; ainda não há janela visual para escolher entre componentes, renomear, apagar ou criar overrides por instância. Não foi incorporado código externo.

O schema do projeto foi elevado para a versão 4. Projetos antigos recebem uma biblioteca vazia durante a migração.

