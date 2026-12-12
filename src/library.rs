use crate::project::{Element, ElementKind};

#[derive(Debug, Clone, Copy)]
pub struct BlockPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
}

pub const BLOCK_PRESETS: &[BlockPreset] = &[
    BlockPreset {
        id: "hero",
        label: "Hero / destaque",
        description: "Título, descrição e chamada para ação",
    },
    BlockPreset {
        id: "features",
        label: "Grade de recursos",
        description: "Três cartões de benefícios",
    },
    BlockPreset {
        id: "stats",
        label: "Indicadores",
        description: "Métricas e números em destaque",
    },
    BlockPreset {
        id: "testimonials",
        label: "Depoimentos",
        description: "Citações de clientes em cartões",
    },
    BlockPreset {
        id: "pricing",
        label: "Planos e preços",
        description: "Três opções de assinatura",
    },
    BlockPreset {
        id: "faq",
        label: "Perguntas frequentes",
        description: "Perguntas e respostas",
    },
    BlockPreset {
        id: "cta",
        label: "Chamada para ação",
        description: "Faixa de conversão com botão",
    },
    BlockPreset {
        id: "contact",
        label: "Contato",
        description: "Informações e chamada de contato",
    },
    BlockPreset {
        id: "newsletter",
        label: "Newsletter",
        description: "Inscrição para novidades",
    },
    BlockPreset {
        id: "footer",
        label: "Rodapé",
        description: "Rodapé com marca e links",
    },
];

fn item(
    kind: ElementKind,
    name: &str,
    content: &str,
    x: i32,
    y: i32,
    width: &str,
    height: &str,
    color: &str,
    background: &str,
    size: u16,
    weight: u16,
    padding: u16,
    radius: u16,
) -> Element {
    let mut element = Element::new(kind);
    element.name = name.into();
    element.content = content.into();
    element.style.position_x = x;
    element.style.position_y = y;
    element.style.width = width.into();
    element.style.height = height.into();
    element.style.color = color.into();
    element.style.background = background.into();
    element.style.font_size = size;
    element.style.font_weight = weight;
    element.style.padding = padding;
    element.style.border_radius = radius;
    element.style.margin = 0;
    element
}
fn heading(name: &str, text: &str, y: i32, size: u16) -> Element {
    item(
        ElementKind::Heading,
        name,
        text,
        0,
        y,
        "auto",
        "auto",
        "#172234",
        "transparent",
        size,
        800,
        8,
        0,
    )
}
fn paragraph(name: &str, text: &str, y: i32) -> Element {
    item(
        ElementKind::Paragraph,
        name,
        text,
        0,
        y,
        "auto",
        "auto",
        "#667085",
        "transparent",
        17,
        400,
        8,
        0,
    )
}
fn card(name: &str, text: &str, x: i32, y: i32, width: &str) -> Element {
    item(
        ElementKind::Section,
        name,
        text,
        x,
        y,
        width,
        "150px",
        "#344054",
        "#f2f5fa",
        15,
        500,
        22,
        12,
    )
}
fn button(text: &str, y: i32) -> Element {
    item(
        ElementKind::Button,
        "Botão de chamada para ação",
        text,
        0,
        y,
        "220px",
        "54px",
        "#ffffff",
        "#536dfe",
        16,
        700,
        12,
        9,
    )
}
pub fn preset_label(id: &str) -> Option<&'static str> {
    BLOCK_PRESETS
        .iter()
        .find(|preset| preset.id == id)
        .map(|preset| preset.label)
}
pub fn build_preset(id: &str) -> Option<Vec<Element>> {
    let elements = match id {
        "hero" => vec![
            heading("Hero · título", "Crie algo extraordinário.", 0, 46),
            paragraph(
                "Hero · descrição",
                "Apresente sua proposta de valor com uma mensagem clara e direta.",
                100,
            ),
            button("Começar agora", 190),
        ],
        "features" => vec![
            heading("Recursos · título", "Tudo o que você precisa", 0, 32),
            paragraph(
                "Recursos · descrição",
                "Uma base completa para tirar suas ideias do papel.",
                64,
            ),
            card(
                "Recurso · velocidade",
                "01  ·  Rápido e simples\nFluxos intuitivos para trabalhar melhor.",
                0,
                132,
                "320px",
            ),
            card(
                "Recurso · flexibilidade",
                "02  ·  Flexível\nAdapte cada detalhe ao seu projeto.",
                350,
                132,
                "320px",
            ),
            card(
                "Recurso · crescimento",
                "03  ·  Escalável\nComece pequeno e evolua sem limites.",
                700,
                132,
                "320px",
            ),
        ],
        "stats" => vec![
            heading("Indicadores · título", "Resultados em números", 0, 32),
            card(
                "Indicador · projetos",
                "1.200+\nProjetos criados",
                0,
                76,
                "250px",
            ),
            card(
                "Indicador · satisfação",
                "98%\nClientes satisfeitos",
                280,
                76,
                "250px",
            ),
            card(
                "Indicador · suporte",
                "24/7\nSuporte disponível",
                560,
                76,
                "250px",
            ),
        ],
        "testimonials" => vec![
            heading("Depoimentos · título", "O que dizem nossos clientes", 0, 32),
            card(
                "Depoimento · cliente 1",
                "“Uma experiência excelente. Superou minhas expectativas.”\n— Alex, cliente",
                0,
                76,
                "320px",
            ),
            card(
                "Depoimento · cliente 2",
                "“Conseguimos lançar nosso projeto muito mais rápido.”\n— Marina, cliente",
                350,
                76,
                "320px",
            ),
            card(
                "Depoimento · cliente 3",
                "“Simples de usar e com resultados incríveis.”\n— Rafael, cliente",
                700,
                76,
                "320px",
            ),
        ],
        "pricing" => vec![
            heading("Preços · título", "Planos para cada momento", 0, 32),
            card(
                "Plano · essencial",
                "ESSENCIAL\nR$ 29 / mês\n\n• Recursos principais\n• Suporte por e-mail",
                0,
                76,
                "320px",
            ),
            card(
                "Plano · profissional",
                "PROFISSIONAL\nR$ 59 / mês\n\n• Todos os recursos\n• Suporte prioritário",
                350,
                76,
                "320px",
            ),
            card(
                "Plano · equipe",
                "EQUIPE\nR$ 99 / mês\n\n• Colaboração\n• Gestão avançada",
                700,
                76,
                "320px",
            ),
        ],
        "faq" => vec![
            heading("FAQ · título", "Perguntas frequentes", 0, 32),
            card(
                "FAQ · pergunta 1",
                "Como funciona?\nVocê começa escolhendo um plano e configura sua conta.",
                0,
                76,
                "680px",
            ),
            card(
                "FAQ · pergunta 2",
                "Posso cancelar quando quiser?\nSim. Você pode gerenciar sua assinatura a qualquer momento.",
                0,
                244,
                "680px",
            ),
            card(
                "FAQ · pergunta 3",
                "Existe suporte?\nNossa equipe está pronta para ajudar.",
                0,
                412,
                "680px",
            ),
        ],
        "cta" => vec![
            item(
                ElementKind::Section,
                "Faixa de conversão",
                "Pronto para começar seu próximo projeto?",
                0,
                0,
                "760px",
                "170px",
                "#ffffff",
                "#182b55",
                24,
                800,
                28,
                16,
            ),
            paragraph(
                "Chamada · descrição",
                "Dê o próximo passo e transforme sua ideia em realidade.",
                72,
            ),
            button("Fale com nossa equipe", 112),
        ],
        "contact" => vec![
            heading("Contato · título", "Vamos conversar?", 0, 36),
            paragraph(
                "Contato · descrição",
                "Conte um pouco sobre seu projeto. Nossa equipe responderá em breve.",
                68,
            ),
            card(
                "Contato · canais",
                "E-mail\ncontato@exemplo.com\n\nTelefone\n(00) 00000-0000\n\nHorário\nSegunda a sexta, 9h às 18h",
                0,
                132,
                "420px",
            ),
            button("Enviar mensagem", 330),
        ],
        "newsletter" => vec![
            item(
                ElementKind::Section,
                "Newsletter · painel",
                "Receba novidades e conteúdos exclusivos.",
                0,
                0,
                "760px",
                "170px",
                "#172b4d",
                "#eef3ff",
                20,
                700,
                26,
                14,
            ),
            paragraph(
                "Newsletter · descrição",
                "Inscreva-se para receber atualizações diretamente no seu e-mail.",
                72,
            ),
            button("Quero receber novidades", 112),
        ],
        "footer" => vec![item(
            ElementKind::Section,
            "Rodapé · fundo",
            "OpenWeb Studio\nCriando experiências digitais melhores.\n\nProduto     Recursos     Sobre     Contato\n\n© 2026 Sua marca. Todos os direitos reservados.",
            0,
            0,
            "900px",
            "190px",
            "#eaf0f7",
            "#172234",
            14,
            500,
            28,
            12,
        )],
        _ => return None,
    };
    Some(elements)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_preset_has_unique_id_and_non_empty_elements() {
        for (index, preset) in BLOCK_PRESETS.iter().enumerate() {
            assert!(
                !BLOCK_PRESETS[index + 1..]
                    .iter()
                    .any(|other| other.id == preset.id)
            );
            assert!(!build_preset(preset.id).unwrap().is_empty());
        }
    }
    #[test]
    fn unknown_preset_is_rejected() {
        assert!(build_preset("not-a-preset").is_none());
    }
}
