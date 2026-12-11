# affectUI → OpenWeb Editor: guia de adaptação

Este documento traduz padrões observados na biblioteca affectUI para o aplicativo desktop nativo OpenWeb Editor. Não é uma cópia de componentes React: cada padrão deve ser implementado em Rust + Slint, com os modelos e callbacks reais do editor.

Referência estudada: https://www.affectui.com/

## Padrões prioritários

| Prioridade | Padrão da referência | Adaptação no OpenWeb Editor | Critério de aceite |
|---|---|---|---|
| P0 | Resizable | Divisórias arrastáveis entre ferramentas, canvas e inspetor | Ajustar larguras sem sobreposição; limites mínimo/máximo; restaurar painéis |
| P0 | Command Menu | Busca global de comandos, páginas, elementos e ferramentas | Pesquisa por texto; atalhos visíveis; execução real; teclado completo |
| P0 | Context Menu | Menu contextual para canvas e camadas | Ações variam conforme o alvo; Escape fecha; foco retorna ao alvo |
| P0 | Breadcrumb | Caminho de página/componente/elemento | Indica contexto atual e permite subir na hierarquia |
| P1 | Empty State | Estados vazios para projeto, assets, camadas e resultados de busca | Orienta a primeira ação, sem texto genérico |
| P1 | Toast / Notification Stack | Feedback para salvar, importar, exportar e falhas | Mensagem curta, sem bloquear o trabalho; erros recuperáveis |
| P1 | Progress Tracker / Stepper | Importação, auditoria e publicação em etapas | Progresso verificável, validação e retomada quando possível |
| P1 | Segmented Control | Viewports Desktop/Tablet/Mobile e modos do editor | Estado selecionado evidente e navegação por teclado |
| P1 | Switch / Checkbox | Preferências e visibilidade | Estado real ligado ao modelo; rótulo acessível |
| P2 | Diff Timeline / Commit Trail | Histórico visual de alterações | Comparar versões e restaurar com segurança |
| P2 | Data Table | Gerenciadores de assets, páginas e tokens | Seleção, ordenação e edição sem perder contexto |
| P2 | Flow Builder | Futuro editor visual de interações | Conexões tipadas, validação e pré-visualização |

## Regras de adaptação

- Não importar dependências React/Tailwind/Framer Motion para o desktop.
- Não reproduzir nomes, marcas, ilustrações ou código proprietário do affectUI.
- Reutilizar os conceitos de estados, hierarquia, feedback e interação.
- Todos os controles devem executar ações reais; evitar protótipos que apenas parecem funcionais.
- A interface deve continuar rápida e previsível em projetos grandes.
- Animações curtas e funcionais; sem brilho ou movimento constante no canvas.
- Acessibilidade por teclado, foco visível e feedback de erro são requisitos, não extras.

## Sequência de implementação sugerida

1. Refatorar os painéis em componentes Slint reutilizáveis e introduzir divisórias redimensionáveis.
2. Criar um registro central de comandos no Rust e uma Command Palette nativa.
3. Unificar menus contextuais, tooltips, atalhos e notificações.
4. Evoluir a lista de camadas para uma árvore hierárquica com grupos.
5. Padronizar estados vazios, progresso, erros e confirmações.
6. Persistir preferências de layout e validar redimensionamento em diferentes resoluções.

## Estado da adaptação

**Já conectado ao código (compilação ainda não verificada):**
- Command Menu com pesquisa por nome e execução de comandos nativos;
- divisórias arrastáveis para redimensionar os painéis laterais;
- busca da lista de camadas, alternância de visibilidade e ações por linha para duplicar/excluir.

**Ainda pendente:** persistência do layout, árvore hierárquica de camadas, menus contextuais dedicados, estados de feedback padronizados e navegação completa por teclado.

Cada item só deve ser marcado como concluído após compilação e validação em execução. O catálogo/guia não substitui essa validação.
