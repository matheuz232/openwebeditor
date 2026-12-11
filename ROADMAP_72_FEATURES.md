# OpenWeb Editor — plano de expansão com 72 funcionalidades

Este documento acompanha a expansão do produto. Os itens marcados [x] estão presentes no código, mas ainda aguardam compilação e validação integrada. Os itens [ ] são planejados; não devem ser anunciados como recursos prontos.

## Base existente (1–12)
1. [x] Aplicativo desktop nativo Rust + Slint.
2. [x] Projetos com múltiplas páginas.
3. [x] Paleta de elementos visuais.
4. [x] Lista de camadas e seleção.
5. [x] Inspetor básico de propriedades.
6. [x] Prévia desktop/tablet/mobile.
7. [x] Salvamento automático e recuperação.
8. [x] Histórico desfazer/refazer.
9. [x] Importação e pasta de assets.
10. [x] Exportação multipágina HTML/CSS/JS.
11. [x] Manifestos declarativos de plugins locais.
12. [x] Janela básica Code Studio integrada.

## Plataforma de plugins (13–28)

13. [x] Inventário de plugins com janela de gerenciamento.
14. [x] Versionamento da API do manifesto.
15. [x] Verificação de compatibilidade com a API.
16. [x] Verificação da versão mínima do editor.
17. [x] Metadados de autor, licença, homepage e descrição.
18. [x] Categorias e tags declaradas.
19. [x] Lista permitida de tipos de ação.
20. [x] Limite de tamanho do manifesto.
21. [x] Limites de ações e conteúdo por pacote.
22. [x] Diagnóstico de IDs duplicados.
23. [x] Diagnóstico de manifestos e ações inválidas.
24. [x] Extensões desativadas permanecem no inventário sem registrar ações.
25. [ ] Catálogo oficial de extensões.
26. [ ] Busca e filtros do Marketplace.
27. [ ] Instalação de pacotes assinados; a instalação atual é local, por pasta.
28. [ ] Atualização, rollback e desinstalação pelo gerenciador.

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
