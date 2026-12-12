# Changelog

Todas as mudanças relevantes do OpenWeb Editor serão registradas aqui.

O projeto ainda não publicou uma versão distribuída validada. A seção abaixo é um rascunho para a primeira release e deve ser revisada após a validação final dos artefatos.

## [0.1.0] — Não publicado (rascunho)

### Destaques previstos
- Aplicativo desktop de edição visual de sites, desenvolvido com Rust e Slint.
- Projetos com múltiplas páginas, persistência em formato `.owe`, autosave, recuperação e backups.
- Canvas de posicionamento livre, seleção múltipla, camadas hierárquicas, containers e ferramentas de alinhamento.
- Componentes reutilizáveis vinculados e biblioteca de blocos nativos.
- Inspetor de estilos, filtros CSS, sombras, temas e pré-visualização Desktop/Tablet/Mobile.
- Exportação de sites estáticos em HTML, CSS e JavaScript.
- Code Studio integrado para edição de arquivos de texto.
- Sistema local de plugins declarativos com ações allowlisted.
- Ferramenta local de remoção de fundo baseada em rembg/BiRefNet, sujeita a dependências Python e download inicial dos modelos.

### Limitações conhecidas a declarar
- O canvas ainda não reproduz em tempo real todo o reflow de Flexbox/CSS Grid nem breakpoints independentes por elemento.
- O Code Studio ainda não oferece LSP, terminal, depurador ou autocomplete avançado.
- O runtime executável WASM, marketplace remoto, assinaturas e permissões efetivas de plugins não estão implementados.
- O catálogo de efeitos inclui itens de roadmap; nem todos os filtros, shaders e ferramentas vetoriais estão disponíveis.
- A remoção de fundo ainda exige Python, dependências e download inicial dos pesos dos modelos.
- A compilação, os testes e os instaladores precisam ser validados antes da publicação.

### Estado
- Esta entrada não é uma declaração de que a versão foi publicada.
- Preencher a data e revisar a lista de alterações após a conclusão da validação de lançamento.
