# Contribuindo com o OpenWeb Editor

Obrigado por considerar contribuir com o OpenWeb Editor. O projeto está em desenvolvimento ativo; mudanças pequenas, bem delimitadas e documentadas são especialmente úteis.

## Antes de começar

1. Consulte o README, o sistema de design e os documentos da área que pretende modificar.
2. Procure issues existentes antes de abrir uma nova.
3. Para mudanças grandes de arquitetura, proponha primeiro a solução em uma issue.
4. Não inclua dependências, fontes, imagens, modelos de IA ou trechos de terceiros sem verificar a licença e registrar a origem.

## Ambiente de desenvolvimento

- Rust estável, edição 2024.
- Dependências nativas exigidas pelo Slint no seu sistema operacional.
- Python 3.10+ e os pacotes de requirements-background-removal.txt apenas para desenvolver/testar a remoção de fundo.

Comandos úteis: cargo fmt --all -- --check, cargo check, cargo test e cargo build --release.

Execute os comandos relevantes para a alteração. Se não puder executá-los, informe isso claramente no pull request; não declare que a compilação ou os testes passaram sem executá-los.

## Diretrizes de implementação

- Preserve compatibilidade com projetos antigos. Mudanças no modelo persistido exigem incremento de CURRENT_SCHEMA_VERSION, migração explícita e testes de leitura de versões anteriores.
- Não descarte campos desconhecidos ou dados de versões futuras silenciosamente.
- Mantenha operações de interface responsivas; tarefas pesadas devem ficar fora da thread da UI.
- Valide entradas vindas de arquivos de projeto, manifests de plugins e campos editáveis.
- Não execute código arbitrário de plugins durante descoberta ou validação.
- Prefira APIs nativas e dependências pequenas.
- Atualize o README e a documentação específica quando o comportamento visível mudar.
- Diferencie recursos implementados, limitações conhecidas e itens de roadmap.

## Pull requests

Inclua o problema resolvido, o comportamento novo, arquivos afetados, passos e resultados de validação, capturas de tela para mudanças visuais e limitações restantes. Mantenha cada pull request focado em um conjunto coerente de mudanças.