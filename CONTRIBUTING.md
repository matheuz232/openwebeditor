# Contribuindo com o OpenWeb Editor

Obrigado por ajudar a melhorar o OpenWeb Editor. O projeto é um aplicativo desktop open source construído em Rust e Slint.

## Antes de começar

1. Leia o README para entender o estado atual e as limitações.
2. Consulte SECURITY.md para reportar vulnerabilidades; não publique detalhes exploráveis em issues públicas.
3. Para mudanças maiores, abra uma issue ou discussão antes de investir em uma implementação extensa.
4. Verifique se a funcionalidade já existe ou está descrita no roadmap.

## Diretrizes de implementação

- Mantenha o núcleo do aplicativo em Rust e a interface em Slint.
- Prefira dependências pequenas e justificadas; explique novas dependências no pull request.
- Preserve compatibilidade dos projetos .owe sempre que possível. Mudanças no schema devem considerar migração e rejeição segura de versões futuras.
- Não execute código arbitrário durante descoberta de plugins. Respeite o modelo declarativo e as ações explicitamente permitidas em PLUGIN_PLATFORM.md.
- Valide caminhos, nomes de arquivos, links, conteúdo importado e dados persistidos como entradas não confiáveis.
- Não inclua credenciais, tokens, arquivos pessoais, binários gerados ou dependências Python instaladas no repositório.
- Atualize documentação e changelog quando uma mudança alterar comportamento visível ou formato de projeto.

## Pull requests

Descreva no PR:

- O problema que a mudança resolve e a abordagem escolhida.
- Os arquivos e áreas afetadas.
- Mudanças de compatibilidade, schema, dependências ou licenças.
- Como a mudança foi validada.
- Limitações conhecidas e trabalho futuro.

Mantenha cada PR focado. Inclua testes automatizados para novas regras de negócio e regressões quando for viável. Não declare testes ou builds como aprovados sem executá-los e registrar o resultado.

## Validação local

Com Rust estável e as dependências nativas exigidas pelo Slint instaladas:

```bash
cargo fmt --all -- --check
cargo check
cargo test
cargo build --release
```

Os workflows do GitHub Actions também documentam verificações de qualidade e empacotamento. O workflow Quality checks é manual; o empacotamento pode ser acionado manualmente ou por uma tag v*. A existência desses workflows não significa que uma execução já tenha passado.

## Dependências e atualizações

O Dependabot verifica semanalmente atualizações do ecossistema Cargo e das GitHub Actions. Revise cada pull request antes de mesclar: confira changelogs, alterações de licença, compatibilidade com a versão mínima de Rust e impacto na plataforma. Não aceite atualizações automaticamente sem revisão.

Mantenha Cargo.lock versionado quando for gerado para estabilizar a resolução usada nos builds do aplicativo.

## Preparação de release

Consulte RELEASE_CHECKLIST.md. Não crie tags nem publique binários até que build, testes, pacotes, licenças de terceiros, ícones, persistência, exportação e validação em ambientes limpos tenham evidências registradas.

A licença do código próprio é dupla: MIT ou Apache-2.0. Dependências, modelos de IA, fontes, ícones e outros materiais de terceiros continuam sujeitos aos próprios termos; consulte THIRD_PARTY_NOTICES.md.
