# Avisos e auditoria de componentes de terceiros

Este arquivo é um inventário inicial para a preparação da versão 0.1.0. Não é uma declaração de que a auditoria legal está concluída. A lista de dependências transitivas só poderá ser fechada depois que o `Cargo.lock` for gerado, revisado e versionado.

## Dependências Rust diretas

| Componente | Uso | Situação da licença |
|---|---|---|
| Slint (`slint`, `slint-build`) | Interface gráfica e compilação da UI | **Ação necessária:** o framework oferece GPLv3, licença royalty-free ou comercial. A opção escolhida para o binário distribuído precisa ser registrada e seus termos cumpridos. |
| Serde | Serialização e desserialização | Verificar licença e avisos da versão efetivamente resolvida. |
| serde_json | Persistência JSON | Verificar licença e avisos da versão efetivamente resolvida. |
| rfd | Diálogos nativos de arquivos | Verificar licença e avisos da versão efetivamente resolvida. |

## Remoção de fundo com IA

O recurso opcional usa Python e dependências declaradas em `requirements-background-removal.txt`, incluindo rembg, Pillow e pymatting. As versões permitidas por intervalos ainda não estão congeladas; registrar as versões instaladas e licenças transitivas antes de empacotar ou redistribuir o ambiente.

Os pesos dos modelos BiRefNet são artefatos separados do código. Verificar a licença do checkpoint exato, os termos do repositório que hospeda o arquivo e as condições de redistribuição antes de incluir qualquer peso no instalador.

Referências de projeto:
- [Slint — licenciamento oficial](https://slint.dev/faqs)
- [Slint — termos e licença do repositório](https://github.com/slint-ui/slint/blob/master/LICENSE.md)
- [rembg — projeto e licença](https://github.com/danielgatis/rembg)
- [BiRefNet — implementação e checkpoints](https://github.com/ZhengPeng7/BiRefNet)
- [Documentação do removedor neste repositório](BACKGROUND_REMOVAL.md)

## Assets do projeto

- Os SVGs em `assets/icons/` são assets próprios do repositório, conforme a documentação atual dessa pasta. Confirmar autoria e manter os avisos correspondentes.
- Não incluir fontes, ícones, imagens de demonstração ou modelos baixados sem registrar origem, versão, licença e atribuição exigida.

## Fechamento da auditoria

- [ ] Gerar e versionar `Cargo.lock`.
- [ ] Exportar a lista completa de dependências Rust diretas e transitivas e verificar licenças incompatíveis.
- [ ] Escolher e registrar a modalidade de licença Slint usada na distribuição; confirmar que a atribuição exigida está visível no app ou na página pública de download.
- [ ] Fixar versões de dependências Python para o recurso opcional e registrar todas as licenças transitivas.
- [ ] Identificar o checkpoint BiRefNet exato baixado por cada variante e arquivar sua licença/termos.
- [ ] Registrar licenças e atribuições de fontes, ícones e demais assets.
- [ ] Gerar avisos de terceiros junto com cada pacote distribuído.

**Importante:** não anunciar que todos os componentes do aplicativo estão sob MIT OR Apache-2.0. Essa expressão se refere ao código próprio do OpenWeb Editor; componentes de terceiros permanecem sob seus próprios termos.
