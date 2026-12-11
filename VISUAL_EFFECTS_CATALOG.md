# Catálogo de filtros, shaders e efeitos visuais

Este documento é o inventário de referência para o estúdio visual do OpenWeb Editor. Ele separa efeitos que podem ser exportados diretamente para CSS/SVG daqueles que exigem processamento de pixels ou GPU. "Catalogado" não significa "já implementado": o inventário é um mapa de funcionalidades e não uma promessa de disponibilidade imediata.

## 1. Filtros CSS nativos

As dez funções padronizadas de `filter` são combináveis e executadas na ordem declarada:

- `blur()`: desfoque gaussiano.
- `brightness()`: brilho/exposição aproximada.
- `contrast()`: contraste.
- `drop-shadow()`: sombra baseada na silhueta alfa.
- `grayscale()`: escala de cinza.
- `hue-rotate()`: rotação de matiz.
- `invert()`: inversão de cores.
- `opacity()`: opacidade do resultado.
- `saturate()`: saturação.
- `sepia()`: sépia.

Também usar `backdrop-filter` para vidro fosco e efeitos aplicados ao conteúdo atrás de um elemento. Referência: [MDN — filter](https://developer.mozilla.org/en-US/docs/Web/CSS/filter), [MDN — Filter Effects](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Filter_effects).

## 2. Primitivas SVG para filtros personalizados

As primitivas abaixo podem ser encadeadas em pipelines SVG. São blocos de construção, não necessariamente botões individuais:

- **Cor:** `feColorMatrix`, `feComponentTransfer`.
- **Geometria:** `feGaussianBlur`, `feOffset`, `feMorphology`, `feDisplacementMap`, `feConvolveMatrix`, `feTile`.
- **Composição:** `feBlend`, `feComposite`, `feMerge`, `feMergeNode`.
- **Geração:** `feFlood`, `feTurbulence`, `feImage`.
- **Luz:** `feDiffuseLighting`, `feSpecularLighting`, com fontes `feDistantLight`, `fePointLight` e `feSpotLight`.
- **Sombra:** `feDropShadow`.

Referências: [MDN — SVG filters](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/Filters), [W3C — Filter Effects](https://www.w3.org/TR/filter-effects/).

## 3. Catálogo de efeitos fotográficos

### Desfoque e profundidade
- Gaussian Blur, Box Blur, Motion Blur, Radial Blur, Zoom Blur.
- Lens Blur, Bokeh, Tilt-Shift, Depth of Field.
- Surface Blur, Smart Blur, Field Blur, Iris Blur.
- Frosted Glass, Background Blur.

### Nitidez e restauração
- Sharpen, Sharpen More, Sharpen Edges, Unsharp Mask.
- High Pass Sharpen, Smart Sharpen.
- Reduce Noise, Median, Despeckle, Dust & Scratches.
- Deband, deblocking e recuperação de detalhes (processamento avançado).

### Cor e tonalidade
- Exposure, Brightness, Contrast, Levels, Curves.
- White Balance, Temperature, Tint, Vibrance, Saturation.
- Hue/Saturation, Color Balance, Channel Mixer.
- Selective Color, Photo Filter, Gradient Map.
- Shadows/Highlights, HDR Toning, Black & White.
- Duotone, Tritone, Split Toning, Color Lookup/LUT.
- Posterize, Threshold, Solarize, Invert.

### Textura, ruído e impressão
- Add Noise, Film Grain, Monochromatic Grain, Color Noise.
- Halftone, Color Halftone, Dot Screen, Line Screen.
- Dither, Ordered Dither, Floyd–Steinberg, Bayer.
- Mosaic, Pixelate, Crystallize, Facet, Fragment.
- Mezzotint, Pointillize, Fibers, Clouds, Difference Clouds.

### Distorção
- Ripple, Wave, ZigZag, Twirl, Spherize.
- Pinch, Bulge, Polar Coordinates, Displace.
- Shear, Distort, Perspective, Lens Correction.
- Barrel/Pincushion, Fisheye, Wave Warp, Turbulence Warp.
- Chromatic Aberration, RGB Split, Glitch, Datamosh.

### Estilização e ilustração
- Find Edges, Trace Contour, Emboss, Bas Relief.
- Oil Paint, Watercolor, Dry Brush, Palette Knife.
- Cutout, Poster Edges, Rough Pastels, Sponge.
- Sketch, Pencil, Charcoal, Chalk, Photocopy.
- Comic/Cartoon, Outline, Crosshatch, Stipple.
- Neon, Glow, Edge Glow, Silhouette, Stamp.

### Renderização e luz
- Lens Flare, Lighting Effects, Gradient Flare.
- Bloom, Glare, God Rays, Volumetric Light.
- Vignette, Light Leaks, Anamorphic Streaks.
- Reflection, Caustics, Refraction, Glass.
- Clouds, Fibers, Plasma, Fractal Noise.

## 4. Shaders e efeitos GPU

Shaders GLSL/WebGL permitem efeitos por pixel e pipelines multipass. A lista abaixo é uma biblioteca de técnicas possíveis:

### Cor e pós-processamento
- Color Grading (lift/gamma/gain), LUT 3D, tone mapping.
- Exposure, Gamma, Contrast, Saturation, Vibrance.
- Posterization, Quantization, Palette Reduction.
- Grayscale, Sepia, Duotone, Night Vision, Thermal/Viridis.

### Lente e câmera
- Bloom, Threshold Bloom, Lens Flare, Ghosting.
- Vignette, Chromatic Aberration, Barrel Distortion.
- Fisheye, Lens Dirt, Depth of Field, Bokeh.
- Motion Blur, Radial Blur, Zoom Blur, Sharpen/Unsharp Mask.

### Textura e retro
- Film Grain, Static Noise, VHS, CRT.
- Scanlines, Phosphor Mask, Subpixel Layout, Flicker.
- Pixelation, Mosaic, Halftone, Dithering.
- Glitch Blocks, RGB Shift, Color Bleed, Datamosh.
- Old Film, Scratches, Dust, Gate Weave.

### Distorção e composição
- Wave, Ripple, Swirl, Twist, Kaleidoscope.
- Displacement Map, Heat Haze, Shockwave.
- Mirror, Tile, Feedback Trails, Zoom Tunnel.
- Blend Modes, Alpha Mask, Luma Mask, Chroma Key.

### Luz e materiais
- Diffuse/Specular Lighting, Normal Mapping, Bump Mapping.
- Rim Light, Fresnel, Matcap, Toon/Cel Shading.
- Outline, Sobel Edge Detection, Laplacian Edge.
- Refraction, Reflection, Environment Mapping.
- God Rays, Volumetric Fog, Caustics (técnicas avançadas).

Referências de repertório: [IVF2 Effects](https://jonaslindemann.github.io/ivf2/effects/), [Rendley WebGL Effects](https://docs.rendley.com/sdk/getting-started/effects/), [CRT-FX](https://github.com/stefanlegg/crt-fx).

## 5. Efeitos de camada e composição

- Drop Shadow, Inner Shadow, Multiple Shadows.
- Outer Glow, Inner Glow, Neon Glow.
- Stroke/Outline: inside, center, outside; sólido, tracejado e gradiente.
- Bevel & Emboss: inner bevel, outer bevel, pillow emboss, contour, texture.
- Satin, Color Overlay, Gradient Overlay, Pattern Overlay.
- Blend modes: normal, multiply, screen, overlay, darken, lighten, color-dodge, color-burn, hard-light, soft-light, difference, exclusion, hue, saturation, color, luminosity.
- Opacity, Fill Opacity, Isolation, clipping e máscaras.

## 6. Ferramentas vetoriais inspiradas no Illustrator

- Fill e Stroke independentes; múltiplos fills/strokes por objeto.
- Gradiente linear, radial, cônico e mesh (mesh é avançado).
- Gradient stops, transparência por stop e gradiente em traço.
- Stroke width, cap, join, miter limit, dash array e alinhamento do traço.
- Clipping Path, Opacity Mask, máscara vetorial e máscara de luminosidade.
- Pattern Fill, pattern transform, pattern repeat e textura vetorial.
- Offset Path, Outline Stroke, Expand/Expand Appearance.
- Booleanas: Union, Subtract, Intersect, Exclude.
- Pathfinder, compound paths, simplify path, join, trim e divide.
- Warp/Envelope, Blend entre formas, Repeat/Radial Repeat, Symmetry.
- Transformações, perspectiva, distorção livre, malha e deformação.
- Contorno variável, pincéis artísticos, caligráficos, scatter e pattern brushes.

## 7. Implementação no OpenWeb Editor

### Disponível nesta etapa
- Propriedades persistentes por elemento para uma pilha textual de filtros CSS.
- Modos de mesclagem CSS.
- Sombra de camada (`box-shadow`) e sombra de texto (`text-shadow`).
- Campos no inspetor e exportação para CSS.
- Validação por allowlist para funções CSS filter e blend modes; não aceitar `url()` arbitrário no campo de filtro.

### Próximas etapas recomendadas
1. Sliders individuais para cada filtro, presets e reordenação não destrutiva da pilha.
2. SVG Filter Builder com primitivas, conexões e preview.
3. Máscaras, clipping, gradientes avançados e múltiplos strokes/fills.
4. Renderizador WebGL com shaders embutidos e pipeline multipass.
5. Pré-visualização em tempo real no canvas, thumbnails e exportação de imagem.
6. Histórico por efeito, toggles de visibilidade, intensidade/opacidade e edição não destrutiva.
7. Importação/exportação de presets e LUTs, com validação de formato e limites de recursos.

**Importante:** CSS/SVG são a primeira camada de compatibilidade para sites exportados. Shaders WebGL exigem runtime JavaScript e suporte GPU no navegador de destino; para imagens estáticas, será necessário renderizar e exportar o resultado como bitmap. O catálogo não implica que todos os efeitos estejam implementados.
