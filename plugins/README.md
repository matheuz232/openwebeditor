# Plugins do OpenWeb Editor

O sistema aceita pacotes declarativos plugin.json. A descoberta não executa binários, bibliotecas nativas, scripts de instalação ou código de terceiros dentro do processo do editor.

## Instalação manual

Coloque uma pasta por extensão em:
- ./plugins/<id>/plugin.json no diretório de trabalho;
- plugins/<id>/plugin.json ao lado do executável;
- %APPDATA%/OpenWebEditor/plugins/<id>/plugin.json no Windows;
- $XDG_DATA_HOME/OpenWebEditor/plugins/<id>/plugin.json no Linux;
- ~/.local/share/OpenWebEditor/plugins/<id>/plugin.json como fallback.

Reinicie o editor para recarregar o catálogo. Instalação, atualização e remoção pela interface ainda são etapas futuras.

## Manifesto v1

~~~json
{
  "id": "meu-plugin",
  "name": "Meu Plugin",
  "version": "1.0.0",
  "description": "Componentes extras",
  "author": "Autor",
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
      "description": "Insere um título",
      "kind": "heading",
      "name": "Título do plugin",
      "content": "Olá, mundo"
    }
  ]
}
~~~

Os campos novos são opcionais; manifests antigos continuam aceitos. Tipos: heading, paragraph, button, section, link, image, divider, spacer, list, container, css e js.

## Validação atual

- ID slug minúsculo com números e hífens, até 64 caracteres.
- Manifesto até 1 MiB; até 100 ações.
- Rótulo até 120 caracteres; campos até 128 KiB.
- Instalação local limitada a 500 arquivos, 20 MiB por arquivo, 100 MiB no total e 12 níveis de diretório.
- Links simbólicos são rejeitados durante a cópia do pacote.
- Tipos de ação em allowlist.
- Compatibilidade por api_version e min_editor_version.
- IDs duplicados, manifestos inválidos e ações inválidas geram diagnósticos.
- enabled=false mantém o pacote no inventário, mas não registra suas ações.
- A descoberta não executa código.

## Segurança

permissions é metadado declarativo, não concessão de acesso. Nenhuma permissão de filesystem, rede, processo ou shell é concedida. CSS e JavaScript são trechos adicionados ao site do usuário; não são executados pelo editor durante a descoberta. Revise-os antes de exportar/publicar.

Assinaturas, hashes, sandbox WASM, consentimento granular e atualização segura ainda não estão implementados. Não instale pacotes de origem desconhecida.
