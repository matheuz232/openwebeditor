# Checklist de lançamento — OpenWeb Editor 0.1.0

Este documento acompanha a preparação da primeira versão pública. Marque um item somente depois de executar e registrar a evidência correspondente.

## Estado da versão

- Versão declarada em `Cargo.toml`: `0.1.0`.
- Classificação recomendada: **0.1.0 Early Access / Preview**, não uma versão estável.
- Estado neste commit: preparação documental e automação adicionadas; release ainda não validada.
- Nenhuma tag ou GitHub Release deve ser criada até os bloqueadores abaixo serem resolvidos.

## Bloqueadores antes da publicação

- [x] **Licença do código próprio:** MIT OR Apache-2.0 aprovada pelo mantenedor e publicada em `LICENSE-MIT` e `LICENSE-APACHE`; o README e o `Cargo.toml` declaram a licença dupla. **Ainda pendente:** concluir a compatibilidade e os avisos de dependências, modelos de IA, fontes, ícones e demais materiais de terceiros antes de redistribuí-los.
- [ ] **Lockfile:** gerar e revisar `Cargo.lock` com a versão de Rust/dependências escolhida e versioná-lo no repositório. No estado revisado, esse arquivo não existe; sem ele, a resolução das dependências pode variar entre builds.
- [ ] **Build multiplataforma:** validar com sucesso o workflow `Quality checks` em Windows, Linux e macOS. O workflow é acionado em pushes para `main`, pull requests para `main` e manualmente. A validação multiplataforma está em andamento na branch `fix/release-0.1.0-build`. A etapa de formatação passou na execução anterior, mas a compilação encontrou erros de constraints na interface Slint; correções foram enviadas e aguardam nova execução. Testes e build otimizado ainda não estão aprovados.
- [ ] **Pacotes:** executar `Build desktop packages` e confirmar que cada sistema gera os artefatos esperados (Windows NSIS, Linux AppImage + DEB, macOS DMG); instalar e abrir cada pacote em ambiente limpo.
- [ ] **Checksums:** conferir o `SHA256SUMS` gerado pelo workflow e validar cada arquivo baixado antes da instalação. O script `tools/generate_checksums.py` gera o manifesto SHA-256 sem dependências externas.
- [ ] **Ícones de instalador:** criar e incluir ícones rasterizados adequados para Windows (.ico), macOS (.icns) e Linux (PNG em tamanhos apropriados). O repositório contém atualmente apenas SVGs; os formatos nativos ainda não foram gerados nem configurados no `Packager.toml`.
- [ ] **Remoção de fundo:** decidir como distribuir o runtime Python, dependências e pesos dos modelos. Alternativas: empacotar runtime/modelos e documentar tamanho/licenças, ou declarar a ferramenta como recurso opcional que exige configuração externa. Não anunciar o app inteiro como independente enquanto essa dependência permanecer.
- [ ] **Identidade e metadados:** revisar nome, ícone, versão, descrição, publisher, identificadores de pacote, direitos autorais e metadados de cada instalador. A configuração inicial do Cargo Packager está em `Packager.toml` (nome, identificador, versão, diretórios, binário, publisher e arquivos de licença). O workflow instala a versão 0.11.8 do empacotador para evitar mudanças inesperadas de CLI. Ainda é necessário validar a configuração em runners reais, confirmar os metadados finais e adicionar ícones nativos nos formatos exigidos antes de considerar os instaladores prontos.
- [ ] **Licenças de terceiros:** concluir `THIRD_PARTY_NOTICES.md` com o grafo resolvido de dependências e os avisos exigidos. O Slint oferece GPLv3, royalty-free para apps desktop/mobile/web ou comercial. Decidir/documentar a opção usada: na royalty-free, manter o badge oficial na página pública onde os binários são apresentados ou incluir o widget AboutSlint em uma janela Sobre acessível pelo menu principal; na GPLv3, cumprir as obrigações da licença para o binário distribuído. A licença MIT OR Apache-2.0 do código próprio não substitui essa obrigação.
- [ ] **Documentos legais:** revisar avisos de terceiros, especialmente dependências transitivas, fontes, ícones e pesos de IA redistribuídos.

## Validação funcional manual

- [ ] Criar projeto, criar/renomear páginas, salvar, fechar e reabrir.
- [ ] Confirmar autosave, recuperação, backup, desfazer/refazer e comportamento após encerramento inesperado.
- [ ] Importar imagens, confirmar cópia de assets, reabrir projeto e exportar sem caminhos quebrados.
- [ ] Testar seleção, multi-seleção, camadas, reordenação, containers, bloqueio e visibilidade.
- [ ] Testar mover, redimensionar, snap de grade e alinhamento em diferentes escalas de tela.
- [ ] Testar componentes reutilizáveis, sincronização de instâncias e persistência.
- [ ] Exportar projeto com várias páginas e verificar HTML, CSS, JavaScript, links, imagens e slugs.
- [ ] Abrir a exportação em pelo menos dois navegadores e conferir Desktop, Tablet e Mobile.
- [ ] Testar CSS/JavaScript personalizados e deixar claro que código inserido pelo usuário será exportado para o site.
- [ ] Testar plugins declarativos inválidos, IDs duplicados e pacotes com links simbólicos; confirmar que descoberta não executa código.
- [ ] Testar remoção de fundo em instalação limpa, primeira execução com download, execução offline após cache e falha sem Python/dependências.
- [ ] Confirmar que o app inicia sem ferramentas de desenvolvimento instaladas, exceto a limitação explicitamente documentada da remoção de fundo.

## Matriz de distribuição

| Plataforma | Artefato esperado | Evidência necessária |
|---|---|---|
| Windows | Instalador NSIS `.exe` | Instalação, abertura, salvar/exportar e desinstalação |
| Linux | AppImage + pacote `.deb` | Execução em instalação limpa e dependências documentadas |
| macOS | `.dmg` | Abrir, permissões, assinatura/notarização conforme distribuição |

O workflow atual envia os arquivos gerados em `dist/*` como artefatos do GitHub Actions e seleciona os formatos por sistema operacional. Isso não comprova, por si só, que todos os formatos geram corretamente ou que os instaladores funcionam. A configuração de `Packager.toml` e a seleção de formatos ainda precisam ser validadas executando o workflow.

## Antes de criar a GitHub Release

- [ ] Atualizar `CHANGELOG.md` com alterações finais e limitações reais.
- [ ] Atualizar README com link para instaladores e instruções específicas por sistema.
- [ ] Anexar notas de versão, o `SHA256SUMS` produzido pelo workflow e avisos de dependências/licenças.
- [ ] Confirmar que os artefatos foram testados em máquinas limpas.
- [ ] Criar tag `v0.1.0` somente após aprovação dos bloqueadores.
- [ ] Publicar como **Pre-release** se ainda houver limitações importantes ou validação incompleta.

## Comandos de validação local

Execute em ambiente de desenvolvimento com Rust estável e dependências nativas do Slint:

```bash
cargo fmt --all -- --check
cargo check
cargo test
cargo build --release
```

Antes da primeira validação, gere o lockfile e revise o diff:

```bash
cargo generate-lockfile
git diff -- Cargo.lock
```

Depois execute os comandos acima. Nenhum deles foi executado como parte desta preparação. O workflow `Quality checks` roda em pushes para `main`, pull requests para `main` e por acionamento manual. O workflow de empacotamento também roda em tags `v*` e manualmente.
