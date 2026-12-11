# Code Studio

O Code Studio é uma janela nativa do OpenWeb Editor para edição manual de arquivos de projeto, sem depender do Visual Studio Code.

## O que já está conectado no código-fonte

- Abrir um arquivo individual pelo seletor nativo.
- Abrir uma pasta de trabalho.
- Navegar pelos arquivos de texto encontrados na pasta.
- Abrir e editar arquivos no painel de texto.
- Salvar o arquivo atual.
- Extensões reconhecidas pelo explorador: HTML, CSS, SCSS, JavaScript, TypeScript, JSX, TSX, JSON, Markdown, TXT, Rust, TOML, YAML, XML, SVG, SQL, Python e Shell.
- O explorador limita a busca a 500 arquivos e cinco níveis de diretório.
- Diretórios ocultos e pastas comuns de dependências/build (target, node_modules, dist, build e vendor) são ignorados.

## Próximas etapas para chegar a um IDE avançado

1. Abas de arquivos e estado de arquivos modificados.
2. Realce sintático por linguagem e números de linha.
3. Busca no arquivo e busca global no workspace.
4. Autocomplete, diagnóstico e navegação por símbolos.
5. Integração LSP com servidores empacotados quando houver suporte e licenças compatíveis.
6. Terminal integrado e tarefas de build.
7. Integração Git para diff, status e commits.
8. Depurador e sistema de extensões isolado.

## Referência de arquitetura

O projeto [rokartur/rscode](https://github.com/rokartur/rscode) foi consultado como referência de experiência de IDE nativa escrita em Rust. O README descreve uma reimplementação extensa do VS Code com GPUI e serviços compatíveis com seu ecossistema. O OpenWeb Editor mantém sua arquitetura escolhida (Rust + Slint) e implementa seu próprio Code Studio; não copia nem incorpora o código-fonte desse projeto.
