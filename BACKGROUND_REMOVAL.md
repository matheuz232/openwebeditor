# Removedor de fundo com IA

O OpenWeb Editor inclui uma ferramenta de recorte local para imagens, integrada ao inspetor de elementos do tipo **Imagem**.

## Como usar

1. Abra um projeto e selecione um elemento de imagem.
2. No inspetor, localize **Remoção de fundo com IA**.
3. Escolha o modelo:
   - **Geral — alta qualidade:** BiRefNet General, padrão para produtos, objetos, ilustrações e cenas comuns.
   - **Retrato — cabelo:** BiRefNet Portrait, especializado em pessoas e contornos de cabelo.
   - **Lite — rápido:** BiRefNet General Lite, menor e mais rápido, com compromisso de detalhe.
4. Clique em **Remover fundo**.
5. O resultado é salvo como PNG com canal alfa e substitui a imagem selecionada. O arquivo original é preservado na pasta de assets do projeto; use **Restaurar imagem original** no inspetor para voltar à origem sem perder o recorte gerado.

A opção de refinamento de bordas usa alpha matting para estimar pixels parcialmente transparentes. Os campos **Borda** e **Suavizar** refinam a máscara alfa após a inferência: valores negativos em Borda contraem a seleção, valores positivos a expandem (−40 a +40 px), e Suavizar aplica feather (0 a 20 px). Comece com valores pequenos; expansão excessiva pode trazer fundo de volta e contração excessiva pode cortar detalhes. O modelo é executado localmente; a imagem não é enviada a um serviço externo.

## Requisitos

- Python 3.10 ou superior disponível no PATH.
- Instale as dependências na raiz do repositório:

```bash
python -m pip install -r requirements-background-removal.txt
```

No Windows, se o comando `python` não funcionar, use:

```powershell
py -3 -m pip install -r requirements-background-removal.txt
```

A primeira execução baixa automaticamente o modelo escolhido e o armazena no cache do rembg. O modelo geral BiRefNet ocupa aproximadamente 1 GB; a variante Lite ocupa aproximadamente 224 MB. É necessário ter conexão com a internet apenas para instalar dependências e baixar os pesos pela primeira vez. As execuções seguintes usam o cache local.

## Modelos e licenças

O mecanismo usa o projeto rembg para inferência ONNX e modelos BiRefNet. O código upstream do BiRefNet é MIT, e as variantes BiRefNet publicadas para uso geral são identificadas como MIT nas distribuições de modelos consultadas. A licença dos pesos continua independente da licença do código: confira o arquivo LICENSE e a página do checkpoint específico antes de redistribuir os pesos.

- [BiRefNet — implementação oficial](https://github.com/ZhengPeng7/BiRefNet)
- [rembg — modelos e API Python](https://github.com/danielgatis/rembg)
- [rembg — documentação de alpha matting e pós-processamento](https://github.com/danielgatis/rembg/blob/main/USAGE.md)

### Por que não usar RMBG 3.0 como padrão?

RMBG 3.0 é um modelo mais recente e a Bria publica um benchmark próprio em que ele supera remove.bg em um conjunto de 234 imagens difíceis. Esse resultado é uma avaliação da própria Bria, não uma garantia universal. O modelo requer GPU com cerca de 32 GB de VRAM e seus pesos são CC BY-NC 4.0; uso comercial exige licença separada. Por isso, não o embutimos como dependência padrão de um editor open source que pode ser usado comercialmente.

- [RMBG 3.0 — benchmark, requisitos e licença](https://huggingface.co/briaai/RMBG-3.0)
- [Documentação Bria — RMBG 3.0](https://docs.bria.ai/self-hosted/rmbg-3)

## Limitações conhecidas

- A inferência roda em uma thread de trabalho separada; a interface permanece responsiva durante o processamento. O botão fica bloqueado até a conclusão para evitar operações duplicadas.
- O modelo escolhido influencia o resultado. Nenhum removedor é perfeito em todo tipo de imagem.
- O alpha matting aumenta o tempo de processamento e pode falhar em imagens com foreground/background muito ambíguos.
- A restauração da imagem original é não destrutiva. Para corrigir o recorte, ative **Editar máscara no canvas**, escolha **Apagar** ou **Restaurar**, pinte sobre a imagem e clique em **Aplicar traços**. O diâmetro é ajustável entre 4 e 240 px. Os pincéis editam somente o canal alfa do PNG atual e não executam a IA novamente; essa etapa usa Pillow e não carrega o modelo de IA. O histórico de traços fica vinculado à imagem em que a pintura começou, impedindo aplicar acidentalmente os traços em outro elemento. Os arquivos temporários recebem nomes exclusivos e o payload é validado antes do processamento.
- O resultado é raster PNG; o elemento vetorial original não é convertido em vetor.

## Próximas melhorias

- Execução assíncrona sem bloquear a interface. (Implementado.)
- Pincéis manuais de apagar/restaurar sobre o canvas, com aplicação não destrutiva à máscara. (Implementado.)
- Preview da transparência em fundo quadriculado e cursor circular do pincel no canvas. (Implementado.)
- Histórico de pincel com desfazer/refazer por gesto antes de aplicar a máscara. (Implementado.)
- Histórico persistente após aplicar, com comparação antes/depois.
- Seleção de múltiplos objetos e modelos especializados para anime, roupas e transparências.
- Adaptador opcional para RMBG 3.0 com licença comercial/API do provedor, sem distribuir pesos não comerciais.
