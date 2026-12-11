# OpenWeb Editor — plano de expansão com 72 funcionalidades

Este documento é um backlog, não uma declaração de que tudo já está implementado. Os itens 1–12 descrevem a base existente; os demais são planejados. Marque um recurso como concluído somente após implementação, testes e validação visual.

## Base existente (1–12)
1. Aplicativo desktop nativo Rust + Slint.
2. Projetos com múltiplas páginas.
3. Paleta de elementos visuais.
4. Lista de camadas e seleção.
5. Inspetor básico de propriedades.
6. Prévia desktop/tablet/mobile.
7. Salvamento automático e recuperação.
8. Histórico desfazer/refazer.
9. Importação e pasta de assets.
10. Exportação multipágina HTML/CSS/JS.
11. Manifestos declarativos de plugins locais.
12. Janela básica Code Studio integrada.

## Plataforma de plugins (13–28)
13. Inventário de plugins instalados.
14. Estado habilitado/desabilitado.
15. Versionamento do schema de manifesto.
16. Compatibilidade da API.
17. Versão mínima do editor.
18. Metadados de autor, licença, site e descrição.
19. Categorias e tags pesquisáveis.
20. Lista permitida de tipos de ação.
21. Limite de tamanho de manifesto.
22. Limite de ações e conteúdo.
23. Diagnóstico de IDs duplicados.
24. Diagnóstico de manifestos inválidos.
25. Catálogo oficial de extensões.
26. Busca e filtros do Marketplace.
27. Instalação de pacotes assinados.
28. Atualização, rollback e desinstalação.

## Segurança e ecossistema (29–42)
29. Identidade do publicador.
30. Verificação SHA-256 de pacotes.
31. Assinatura criptográfica.
32. Tela de revisão de permissões.
33. Concessão e revogação granular.
34. Runtime WASM isolado.
35. Limites de memória e execução WASM.
36. API de capacidades permitidas.
37. Intermediador de acesso à rede.
38. Intermediador de acesso a arquivos do projeto.
39. Modo de segurança para iniciar sem plugins.
40. Isolamento de falhas e diagnósticos.
41. SDK Rust para desenvolvedores.
42. CLI de validação e empacotamento.

## Editor visual (43–58)
43. Posicionamento livre no canvas.
44. Alças de redimensionamento direto.
45. Guias de alinhamento e encaixe inteligente.
46. Seleção múltipla e agrupamento.
47. Camadas aninhadas e símbolos reutilizáveis.
48. Copiar e colar estilos.
49. Variantes e propriedades de componentes.
50. Componentes globais reutilizáveis.
51. Estilos responsivos por breakpoint.
52. Controles de Grid e Flexbox.
53. Tokens de design e variáveis compartilhadas.
54. Gerenciador de escala tipográfica.
55. Editor de paletas com importação/exportação.
56. Edição e otimização SVG.
57. Corte, ponto focal e compressão de imagens.
58. Timeline de animação e keyframes.

## Code Studio e qualidade (59–72)
59. Realce sintático.
60. Editor com múltiplas abas e estado não salvo.
61. Busca e substituição no workspace.
62. Navegação por símbolos e estrutura do código.
63. Autocomplete e snippets.
64. Integração LSP.
65. Terminal integrado com escopo explícito do workspace.
66. Interface visual de Git, diff e commits.
67. Diagnósticos HTML/CSS/JS.
68. Auditoria de acessibilidade.
69. Auditoria SEO e metadados.
70. Relatório de desempenho e assets.
71. Servidor de prévia local com live reload.
72. Perfis de exportação e adaptadores de deploy.

## Ordem de entrega

- Marco A: validação de schema, diagnósticos, documentação e template.
- Marco B: UI do inventário, importação/remoção/ativação e validação local.
- Marco C: catálogo oficial, pacotes assinados, atualização e rollback.
- Marco D: permissões e runtime WASM isolado.
- Marco E: SDK, ferramentas de desenvolvedor e publicação comunitária.
- Trilha paralela: implementar recursos visuais, Code Studio e qualidade em incrementos pequenos e testáveis.
