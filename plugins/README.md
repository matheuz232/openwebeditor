# Plugins do OpenWeb Editor

O sistema atual aceita pacotes declarativos plugin.json. A descoberta não executa binários, bibliotecas nativas, scripts de instalação ou código do plugin dentro do processo do editor.

## Instalação manual

Coloque uma pasta por extensão em um destes locais:

- ./plugins/<id>/plugin.json no diretório de trabalho;
- plugins/<id>/plugin.json ao lado do executável;
- %APPDATA%/OpenWebEditor/plugins/<id>/plugin.json no Windows;
- $XDG_DATA_HOME/OpenWebEditor/plugins/<id>/plugin.json no Linux;
- ~/.local/share/OpenWebEditor/plugins/<id>/plugin.json como fallback.

Reinicie o editor para recarregar o catálogo. O gerenciador visual com instalação, atualização e remoção sem reiniciar está no plano de implementação.

## Manifesto v1 compatível

~~~json
{
  "id": "meu-plugin",
  "name": "Meu Plugin",
  "version": "1.0.0",
  "description": "Componentes extras para meu fluxo",
  "author": "Nome do autor",
  "license": "MIT",
  "homepage": "https://example.com",
  "enabled": true,
  "api_version": 1,
  "min_editor_version": "0.1.0",
  "categories": ["components"],
  "tags": ["layout", "content"],
  "permissions": [],
  "actions": [
    {
      "label": "Adicionar título",
      "description": "Insere um título de destaque",
      "kind": "heading",
      "name": "Título do plugin",
      "content": "Olá, mundo"
    }
  ]
}
~~~

Os campos novos são opcionais; manifests antigos continuam aceitos. Tipos de ação: heading, paragraph, button, section, link, image, divider, spacer, list, container, css e js.

## Regras de validação atuais

- ID em slug minúsculo, com números e hífens; até 64 caracteres.
- Manifesto limitado a 1 MiB.
- Até 100 ações por extensão.
- Rótulo de ação limitado a 120 caracteres.
- Campos individuais de conteúdo limitados a 128 KiB.
- Tipos de ação em allowlist.
- Compatibilidade por api_version e min_editor_version.
- IDs duplicados, manifestos inválidos e ações inválidas geram diagnósticos.
- enabled: false mantém o pacote no inventário, mas não disponibiliza suas ações.
- A descoberta não executa código.

## Segurança e permissões

permissions é metadado declarativo nesta versão, não uma concessão de acesso. Nenhuma permissão de filesystem, rede, processo, shell ou sistema operacional é concedida a plugins. CSS e JavaScript são trechos adicionados ao site que o usuário está construindo; eles não são executados pelo processo nativo do editor durante a descoberta. Revise esses trechos antes de exportar/publicar.

Não instale pacotes de origem desconhecida. A assinatura criptográfica, verificação de hash, sandbox WASM, tela de consentimento granular e atualização segura fazem parte das etapas futuras da plataforma.

## Diretrizes para autores

- Use IDs estáveis e versões semânticas.
- Declare apenas permissões estritamente necessárias.
- Não inclua segredos, tokens ou credenciais.
- Prefira ações pequenas, previsíveis e reversíveis.
- Documente fontes externas, licenças e uso de dados.
- Mantenha compatibilidade com a API declarada.
