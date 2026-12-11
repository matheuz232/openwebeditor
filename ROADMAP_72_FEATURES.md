# OpenWeb Editor — programa de expansão 10K+

Este documento separa **recursos existentes**, **entregas em desenvolvimento** e **blueprints planejados**. Um blueprint não é uma funcionalidade implementada: ele descreve uma combinação de domínio, capacidade e contexto que poderá virar uma extensão, ferramenta ou fluxo após desenvolvimento e validação.

## Estado real do produto

- Núcleo visual, projetos, páginas, exportação, Code Studio básico e plataforma declarativa local: presentes no código, ainda aguardando compilação e validação integrada.
- Plugin Manager: inventário, diagnóstico, importação local de pasta e recarga.
- Marketplace: janela nativa de descoberta por domínio, atalho para plugins instalados e importação local validada.
- Ainda não existe catálogo remoto, login de publicador, avaliações, pagamento, distribuição automática, assinatura criptográfica ou runtime WASM.

## Programa de 10.240 blueprints de recursos

A matriz expansível combina:
- 16 domínios de produto;
- 16 capacidades de software;
- 40 contextos de uso.

Resultado: **16 × 16 × 40 = 10.240 blueprints únicos**. Eles são especificações planejadas e não devem ser anunciados como funcionalidades já prontas.

O gerador reproduz a matriz e grava JSON para triagem, priorização, atribuição e acompanhamento. Cada item tem ID estável, domínio, capacidade, contexto e estado inicial `proposed`.

Execute:
```bash
python3 tools/generate_feature_catalog.py --output feature-catalog/blueprints.json
```

## Domínios (16)

1. Canvas e layout
2. Tipografia
3. Cores e tokens
4. Componentes
5. Assets e mídia
6. Animação e interação
7. Responsividade
8. CMS e conteúdo
9. SEO e descoberta
10. Acessibilidade
11. Performance
12. Colaboração
13. Integrações
14. Automação
15. Code Studio
16. Publicação e deploy

## Capacidades (16)

1. Criar
2. Editar
3. Duplicar
4. Organizar
5. Validar
6. Converter
7. Importar
8. Exportar
9. Automatizar
10. Visualizar
11. Comparar
12. Auditar
13. Otimizar
14. Sincronizar
15. Compartilhar
16. Monitorar

## Contextos (40)

Página institucional, landing page, portfólio, blog, documentação, dashboard, loja virtual, catálogo, página de produto, checkout, formulário, campanha, evento, comunidade, área de membros, painel administrativo, aplicativo web, site multilíngue, design system, biblioteca de componentes, microsite, página pessoal, currículo, agência, SaaS, marketplace, diretório, portal, intranet, base de conhecimento, newsletter, página de captura, página de preços, central de suporte, página de status, página de login, onboarding, relatório, galeria e site editorial.

## Entregas rastreadas (72 itens iniciais)

### Base existente (1–12)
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

### Plataforma de plugins e Marketplace (13–28)
13. [x] Inventário de plugins.
14. [x] Versionamento da API.
15. [x] Compatibilidade da API.
16. [x] Versão mínima do editor.
17. [x] Metadados de publicador.
18. [x] Categorias e tags.
19. [x] Lista permitida de ações.
20. [x] Limite de manifesto.
21. [x] Limites de ações e conteúdo.
22. [x] Diagnóstico de IDs duplicados.
23. [x] Diagnóstico de manifestos e ações.
24. [x] Extensões desativadas não registram ações.
25. [x] Janela Marketplace local.
26. [x] Importação local validada a partir do Marketplace.
27. [ ] Catálogo oficial remoto e pesquisa online.
28. [ ] Atualização, rollback e desinstalação pelo gerenciador.

### Segurança e ecossistema (29–42)
29. [ ] Identidade verificável do publicador.
30. [ ] Hash SHA-256 de pacotes.
31. [ ] Assinatura criptográfica.
32. [ ] Revisão visual de permissões.
33. [ ] Concessão e revogação granular.
34. [ ] Runtime WASM isolado.
35. [ ] Limites de memória e execução.
36. [ ] API de capacidades permitidas.
37. [ ] Intermediador de acesso à rede.
38. [ ] Intermediador de acesso a arquivos.
39. [ ] Modo de segurança sem plugins.
40. [ ] Isolamento de falhas.
41. [ ] SDK de extensões.
42. [ ] CLI de validação e empacotamento.

### Editor visual (43–58)
43. [ ] Posicionamento livre no canvas.
44. [ ] Alças de redimensionamento.
45. [ ] Guias e encaixe inteligente.
46. [ ] Seleção múltipla e agrupamento.
47. [ ] Camadas aninhadas e símbolos.
48. [ ] Copiar e colar estilos.
49. [ ] Variantes de componentes.
50. [ ] Componentes globais.
51. [ ] Estilos por breakpoint.
52. [ ] Controles Grid e Flexbox.
53. [ ] Tokens de design.
54. [ ] Escala tipográfica.
55. [ ] Editor de paletas.
56. [ ] Ferramentas SVG.
57. [ ] Corte e compressão de imagens.
58. [ ] Timeline e keyframes.

### Code Studio e qualidade (59–72)
59. [ ] Realce sintático.
60. [ ] Múltiplas abas.
61. [ ] Busca e substituição.
62. [ ] Navegação por símbolos.
63. [ ] Autocomplete e snippets.
64. [ ] Integração LSP.
65. [ ] Terminal integrado seguro.
66. [ ] Git visual.
67. [ ] Diagnósticos HTML/CSS/JS.
68. [ ] Auditoria de acessibilidade.
69. [ ] Auditoria SEO.
70. [ ] Relatório de desempenho.
71. [ ] Servidor de prévia com live reload.
72. [ ] Perfis de exportação e adaptadores de deploy.

## Priorização recomendada

1. Validar a compilação e corrigir regressões antes de ampliar o runtime.
2. Finalizar instalação, remoção, ativação e atualização de plugins.
3. Construir catálogo remoto com revisão, assinatura e distribuição segura.
4. Implementar WASM e permissões efetivas antes de permitir plugins executáveis.
5. Avançar no canvas (redimensionamento, posicionamento, seleção múltipla).
6. Evoluir Code Studio com abas, realce, busca e diagnósticos.
7. Transformar blueprints priorizados em entregas pequenas, testadas e documentadas.

**Regra de comunicação:** somente marcar um blueprint como concluído depois de existir implementação, testes e validação integrada.