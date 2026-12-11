# OpenWeb Editor — roadmap de funcionalidades nativas 10K+

Este roadmap é sobre o **software principal**. Os itens são capacidades nativas do aplicativo desktop, não plugins. Um blueprint é uma especificação de backlog; não significa que o recurso já exista no código.

## Direção do produto

O OpenWeb Editor deve evoluir para um ambiente profissional de criação, edição, inspeção, teste e publicação de sites. O fluxo principal deve funcionar sem instalar plugins, extensões, Node.js ou ferramentas externas.

## Estado atual conhecido

- Aplicativo desktop nativo em Rust + Slint.
- Projetos multipágina, paleta de elementos, camadas, inspetor básico e prévia responsiva.
- Importação de assets, salvamento automático, histórico básico e exportação HTML/CSS/JS.
- Code Studio inicial para abrir e editar arquivos de texto.
- Ainda faltam recursos profissionais importantes: alças de redimensionamento no canvas, posicionamento livre, breakpoints independentes completos, editor de código avançado, depuração, colaboração, testes integrados e publicação assistida.
- A compilação integrada e os testes ainda precisam ser executados.

## Catálogo de 10.240 funcionalidades nativas

A matriz combina:
- 32 módulos nativos do editor;
- 16 capacidades;
- 20 fluxos de trabalho.

**32 × 16 × 20 = 10.240 blueprints de funcionalidades do produto principal.**

Gere o catálogo JSON com:

```bash
python3 tools/generate_feature_catalog.py --output feature-catalog/core-features.json
```

Cada item contém ID estável, nome, módulo, capacidade, fluxo de trabalho, tipo `native-core-feature` e estado inicial `proposed`. Nenhum item é marcado como implementado automaticamente.

## Os 32 módulos nativos

1. Canvas visual
2. Camadas e hierarquia
3. Ferramentas de seleção
4. Transformação e redimensionamento
5. Motor de layout
6. Tipografia
7. Cores e design tokens
8. Efeitos visuais
9. Componentes e símbolos
10. Biblioteca de assets
11. Edição de imagens
12. SVG e vetores
13. Timeline e animações
14. Interações e eventos
15. Breakpoints responsivos
16. Páginas e rotas
17. CMS e conteúdo
18. Formulários e entradas
19. Dados e bindings
20. Editor HTML
21. Editor CSS
22. Editor JavaScript
23. Inteligência de código
24. Prévia e depuração
25. Ferramentas de SEO
26. Acessibilidade
27. Otimização de performance
28. Testes e validação
29. Gerenciamento de projetos
30. Controle de versão
31. Colaboração
32. Publicação e deploy

## Capacidades transversais (16)

Criar, editar, configurar, inspecionar, transformar, organizar, reutilizar, importar, exportar, visualizar, validar, otimizar, automatizar, comparar, recuperar e processar em lote.

## Fluxos de trabalho (20)

Elemento individual, seleção múltipla, página inteira, projeto inteiro, breakpoint desktop, breakpoint tablet, breakpoint mobile, componente reutilizável, design system, imagem, vetor, sequência de animação, interação do usuário, edição de conteúdo, fluxo de formulário, arquivo de código, prévia do site, auditoria de qualidade, espaço de trabalho em equipe e publicação em produção.

## Roadmap de implementação priorizado

### Fase 1 — Canvas profissional
- Redimensionar elementos diretamente com alças.
- Posicionamento livre e controles X/Y.
- Guias, réguas, snapping e alinhamento inteligente.
- Seleção múltipla, agrupamento e bloqueio de camadas.
- Zoom, pan, minimapa e navegação por canvas.
- Grid, Flexbox e constraints com controles visuais.
- Breakpoints independentes com herança configurável.

### Fase 2 — Design e componentes
- Componentes reutilizáveis com propriedades e variantes.
- Símbolos, instâncias e overrides.
- Tokens globais de cor, tipografia, espaçamento e raio.
- Gradientes, sombras, bordas, filtros e estados.
- Editor de SVG e ferramentas de imagem.
- Biblioteca de seções e padrões nativos.

### Fase 3 — Código profissional
- Syntax highlighting e múltiplas abas.
- Busca global, replace, snippets e autocomplete.
- Formatação e lint para HTML, CSS e JavaScript.
- Navegação por símbolos e diagnósticos.
- Integração LSP opcional e terminal integrado controlado.
- Git visual, diff e histórico de alterações.

### Fase 4 — Interação e dados
- Timeline com keyframes e easing.
- Interações por gatilho, estado e ação.
- Formulários com validação e estados.
- CMS visual, coleções e campos dinâmicos.
- Data bindings e fontes de dados configuráveis.

### Fase 5 — Qualidade e inteligência
- Auditoria de acessibilidade e navegação por teclado.
- SEO técnico, metadados e sitemap.
- Relatórios de performance e otimização de assets.
- Testes de links, formulários e responsividade.
- Assistente de IA para gerar, explicar, refatorar e revisar código, sempre com aprovação antes de alterar o projeto.

### Fase 6 — Projeto e publicação
- Gerenciamento de ambientes e variáveis.
- Versionamento, snapshots e recuperação granular.
- Colaboração e comentários.
- Prévia local com live reload.
- Exportação avançada, adaptadores de deploy e publicação assistida.

## Como medir progresso

- Não contar combinações do catálogo como recursos entregues.
- Marcar um recurso como concluído apenas quando estiver implementado no núcleo, coberto por testes e validado na aplicação.
- Priorizar primeiro o canvas e o layout, porque são o centro da experiência de edição visual.
- Manter plugins como extensão opcional, sem exigir plugins para funcionalidades essenciais.
