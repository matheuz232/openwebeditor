# Plugins do OpenWeb Editor

O OpenWeb Editor oferece extensões locais em pacotes de metadados JSON. Um pacote pode adicionar ações prontas ao painel **Extensões**, criar elementos e incluir CSS ou JavaScript no projeto.

## Instalação

Crie uma pasta por plugin em um destes locais:

- `./plugins/<id>/plugin.json` ao lado do diretório de trabalho;
- `plugins/<id>/plugin.json` ao lado do executável;
- `%APPDATA%/OpenWebEditor/plugins/<id>/plugin.json` no Windows;
- `~/.local/share/OpenWebEditor/plugins/<id>/plugin.json` no Linux/macOS.

Reinicie o aplicativo para descobrir os pacotes.

## Formato do manifesto

```json
{
  "id": "meu-plugin",
  "name": "Meu Plugin",
  "version": "1.0.0",
  "enabled": true,
  "actions": [
    {
      "label": "Adicionar título",
      "kind": "heading",
      "name": "Título do plugin",
      "content": "Olá, mundo"
    }
  ]
}
```

Tipos de ação disponíveis: `heading`, `paragraph`, `button`, `section`, `link`, `image`, `divider`, `spacer`, `list`, `container`, `css` e `js`.

Plugins são dados declarativos: não executam binários nem código arbitrário durante a descoberta. CSS e JavaScript declarados pelo usuário são incorporados ao site exportado e devem ser revisados antes de publicar.
