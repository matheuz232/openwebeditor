# OpenWeb Editor — Design System

## Direção visual

O OpenWeb Editor é uma ferramenta desktop profissional para criação visual de sites. A interface deve parecer uma suíte criativa nativa: densa quando necessário, silenciosa quando possível, com hierarquia tipográfica forte, superfícies em camadas e feedback preciso.

**Referência de interação:** affectUI (https://www.affectui.com/). A referência é usada para estudar padrões de interface, não para copiar código, componentes React, identidade visual ou ativos proprietários.

## Fundamentos

- **Tema escuro:** grafite profundo, superfícies ligeiramente elevadas e bordas discretas.
- **Tema claro:** superfícies neutras, contraste tipográfico alto e divisórias suaves.
- **Acento:** índigo/azul reservado para ação primária, foco e seleção; cores semânticas para sucesso, aviso e erro.
- **Tipografia:** sistema sans-serif com escala consistente; títulos de painel compactos e labels em caixa alta apenas para metadados.
- **Ícones:** SVG locais, traço consistente e significado reconhecível; evitar misturar glifos Unicode decorativos com ícones de estilos diferentes.
- **Raios:** 6 px para controles compactos, 8 px para itens, 10–12 px para painéis.
- **Movimento:** 100–140 ms para feedback; 160–220 ms para menus e painéis; sem animação contínua decorativa no canvas.

## Arquitetura da interface

1. **Barra superior:** identidade, nome do projeto, estado de salvamento e ações de arquivo/exportação.
2. **Painel esquerdo:** ferramentas de criação, páginas, assets e hierarquia.
3. **Canvas central:** superfície principal, com viewport e controles contextuais.
4. **Inspetor direito:** propriedades do elemento selecionado, agrupadas por intenção.
5. **Barra inferior:** estado do projeto, autosave e informações do ambiente.

O canvas deve receber a maior área útil. Painéis laterais não devem competir visualmente com o documento.

## Padrões inspirados no affectUI

### 1. Command Menu
Uma única superfície de busca para encontrar ações do editor, ferramentas, páginas e comandos. Deve priorizar correspondência por nome, agrupar resultados por contexto, mostrar atalhos e permitir navegação por teclado. Não deve ser apenas uma caixa de busca decorativa: cada resultado precisa executar uma ação real.

### 2. Painéis redimensionáveis
Divisórias com área de pega clara, limites mínimo/máximo e feedback durante o arraste. A largura dos painéis deve ser independente; recolher e restaurar um painel não pode perder o estado do outro. A implementação deve manter o canvas utilizável em janelas menores.

### 3. Hierarquia e listas
Árvore de camadas com indentação, ícones por tipo, seleção persistente, visibilidade e ações contextuais. Listas longas devem ter estados vazios, rolagem previsível e seleção evidente, sem transformar cada linha em um cartão pesado.

### 4. Estados de interface
Todo fluxo assíncrono ou potencialmente destrutivo precisa de estados claros:
- vazio: explicar o que falta e oferecer uma ação inicial;
- carregando: indicar o que está acontecendo sem bloquear áreas não relacionadas;
- sucesso: confirmação discreta e curta;
- erro: explicar o problema e oferecer recuperação;
- confirmação: mostrar consequência antes de excluir, substituir ou publicar;
- desfazer: preservar reversibilidade sempre que possível.

### 5. Controles e microinterações
Campos, seletores, menus, alternadores, botões e abas devem compartilhar altura, tipografia, foco e estados hover/pressed/disabled. Atalhos devem aparecer junto das ações. Tooltips devem esclarecer controles icon-only. A animação deve explicar mudança de estado, não ornamentar.

### 6. Fluxos compostos
Operações maiores — importação, auditoria, publicação e configuração — devem ser divididas em etapas com progresso, validação por etapa e resumo final. A pessoa deve conseguir entender o que já foi concluído e o que ainda depende dela.

## Princípios de interação

- Ação principal evidente; ações secundárias discretas.
- Feedback imediato para seleção, arraste, edição e salvamento.
- Teclado como caminho de primeira classe, não como complemento.
- Menus contextuais próximos ao objeto que os originou.
- Evitar modais para tarefas simples; preferir popovers ou painéis locais quando apropriado.
- Não esconder ações importantes exclusivamente em hover.
- Respeitar preferência de movimento reduzido quando suportada pela versão-alvo do Slint.

## Estado atual e limites

A interface atual já tem barra superior, painel de ferramentas, canvas, inspetor, camadas, temas e janelas auxiliares. A referência affectUI orienta a evolução; não significa que todos os padrões abaixo já estejam implementados.

Implementado no código nesta etapa (ainda aguardando compilação e validação em execução):
- Command Menu com busca filtrada no Rust, atalhos por categoria e ações reais para criação, páginas, salvar, exportar, histórico, seleção, tema, inspetor e janelas auxiliares;
- divisórias arrastáveis para ajustar a largura dos painéis esquerdo e direito, com limites mínimos/máximos;
- ações por camada para duplicar e excluir diretamente na lista.

Ainda precisam de implementação e validação:
- persistência das larguras dos painéis entre sessões;
- árvore hierárquica com grupos, aninhamento, recolhimento e reordenação entre grupos (o modelo atual continua sendo uma lista plana);
- menus contextuais nativos, tooltips completos e navegação Escape/foco do Command Menu;
- estados vazios/carregamento/erro/sucesso consistentes;
- componentes nativos reutilizáveis para controles e feedback;
- navegação por teclado e foco visível em todos os fluxos.

## Code Studio

O Code Studio é uma janela nativa separada. A primeira versão permite abrir arquivos ou uma pasta de trabalho, editar texto e salvar. Syntax highlighting, LSP, terminal, depuração e Git UI permanecem no roadmap. Ver `CODE_STUDIO.md`.

## Critério de qualidade

Uma melhoria visual só é considerada concluída quando:
1. existe comportamento funcional por trás do controle;
2. estados normal, hover, foco, pressionado, desabilitado e erro foram considerados;
3. funciona com mouse e teclado quando aplicável;
4. respeita tema claro/escuro;
5. não reduz desnecessariamente o espaço do canvas;
6. foi validada em execução no Windows, Linux e macOS quando aplicável.
