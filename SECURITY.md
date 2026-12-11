# Política de segurança

A segurança do OpenWeb Editor é tratada como parte do desenvolvimento, especialmente porque o aplicativo abre arquivos de projeto, importa assets, exporta HTML/CSS/JavaScript e aceita pacotes de plugins.

## Reportar uma vulnerabilidade

**Não publique detalhes exploráveis em uma issue pública.**

Use o recurso Report a vulnerability na aba Security do repositório GitHub para enviar um GitHub Security Advisory privado. Inclua, se possível, a versão/commit afetado e sistema operacional, passos mínimos para reproduzir, impacto observado e um exemplo de arquivo de teste sem dados pessoais.

Se o recurso de advisory privado não estiver disponível, abra uma issue pública apenas solicitando um canal privado, sem incluir payloads ou detalhes exploráveis.

## Áreas de atenção

- Arquivos .owe e JSON antigos, atuais, malformados ou de versões futuras.
- Caminhos de assets e destinos de exportação.
- Sanitização de links, atributos e valores CSS no HTML exportado.
- Manifestos, cópias de arquivos e permissões de plugins.
- Execução de processos Python para remoção de fundo.
- Código HTML, CSS e JavaScript personalizado fornecido pelo próprio usuário.

## Escopo e limitações

O usuário pode inserir JavaScript personalizado no site que está criando; esse código é intencionalmente exportado como parte do site. Isso não deve ser confundido com execução de código de plugin no processo hospedeiro do editor.

O sistema atual de plugins é declarativo e não deve executar binários ou código arbitrário durante descoberta. Não considere o marketplace local como uma fonte de pacotes confiáveis por padrão.

Não há garantia de que toda a superfície de ataque esteja coberta. Relatórios responsáveis ajudam a identificar e corrigir problemas antes da divulgação pública.