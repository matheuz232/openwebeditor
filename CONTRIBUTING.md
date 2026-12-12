# Checklist de lançamento — OpenWeb Editor 0.1.0

Este documento acompanha a preparação da primeira versão pública. Marque um item somente depois de executar e registrar a evidência correspondente.

## Estado da versão

- Versão declarada em `Cargo.toml`: `0.1.0`.
- Classificação recomendada: **0.1.0 Early Access / Preview**, não uma versão estável.
- Estado neste commit: preparação documental e automação adicionadas; release ainda não validada.
- Nenhuma tag ou GitHub Release deve ser criada até os bloqueadores abaixo serem resolvidos.

## Bloqueadores antes da publicação

- [ ] **Licença:** escolher e aprovar formalmente a licença do código; publicar o arquivo `LICENSE` e refletir a decisão no README e nos metadados aplicáveis. Não presumir permissões open source enquanto isso não existir.
- [ ] **Build multiplataforma:** executar o workflow `Quality checks` e corrigir todos os erros de formatação, compilação e testes nos três sistemas.
- [ ] **Pacotes:** executar `Build desktop packages` e confirmar que cada sistema gera os artefatos esperados; instalar e abrir cada pacote em ambiente limpo.
- [ ] **Remoção de fundo:** decidir como distribuir o runtime Python, dependências e pesos dos modelos. Alternativas: empacotar runtime/modelos e documentar tamanho/licenças, ou declarar a ferramenta como recurso opcional que exige configuração externa. Não anunciar o app inteiro como independente enquanto essa dependência permanecer.
- [ ] **Identidade e metadados:** revisar nome, ícone, versão, descrição, publisher, identificadores de pacote, direitos autorais e metadados de cada instalador.
- [ ] **Documentos legais:** publicar licença escolhida e revisar avisos de terceiros, especialmente dependências, fontes, ícones e pesos de IA redistribuídos.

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
| Linux | AppImage e/ou pacote `.deb` | Execução em instalação limpa e dependências documentadas |
| macOS | `.dmg` | Abrir, permissões, assinatura/notarização conforme distribuição |

O workflow atual envia os arquivos gerados em `dist/*` como artefatos do GitHub Actions. Isso não comprova, por si só, que todos os formatos estão configurados ou que os instaladores funcionam. Conferir a configuração do Cargo Packager e os artefatos reais.

## Antes de criar a GitHub Release

- [ ] Atualizar `CHANGELOG.md` com alterações finais e limitações reais.
- [ ] Atualizar README com link para instaladores e instruções específicas por sistema.
- [ ] Anexar notas de versão, checksums SHA-256 e avisos de dependências/licenças.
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

Os comandos acima estão documentados; nenhum deles foi executado como parte da preparação desta checklist.


## Preparar uma versão

Antes de propor uma release:

1. Confirme a versão em `Cargo.toml` e atualize `CHANGELOG.md`.
2. Gere e versione `Cargo.lock`; revise atualizações transitivas e mantenha a mesma resolução nas plataformas.
3. Consulte `RELEASE_CHECKLIST.md` e não marque itens sem evidência.
4. Execute `Quality checks` no GitHub Actions e registre os resultados.
5. Para uma tag de release, execute `Build desktop packages`; instale e teste os artefatos em máquinas limpas.
6. Confirme licença, avisos de terceiros, dependências opcionais e limitações conhecidas.
7. Não crie tag ou publique release enquanto houver bloqueadores abertos.

O workflow `Quality checks` é manual para evitar compilações/testes automáticos inesperados em cada push. O workflow de empacotamento roda manualmente ou quando uma tag `v*` é enviada.
