//! Equations as MathML (W3C MathML Core / Presentation MathML) via `waraq-math`.

pub use waraq_math::mathml::{NS, UNICODEMATH};

pub fn to_mathml(nodes: &[writewaraq_doc::math::MNode], display: bool, linear: &str) -> String {
    let linear = if linear.is_empty() { writewaraq_doc::math::to_linear(nodes) } else { linear.to_string() };
    linear_to_mathml(&linear, display)
}

pub fn linear_to_mathml(linear: &str, display: bool) -> String {
    let tree = waraq_math::math::parse_linear(linear);
    waraq_math::mathml::to_mathml(&tree, display, linear)
}

pub fn parse(html_or_math: &str) -> Option<Vec<writewaraq_doc::math::MNode>> {
    let ml = waraq_math::mathml::parse(html_or_math)?;
    let tree = waraq_math::mathml::to_tree(&ml);
    let linear = waraq_math::math::to_linear(&tree);
    Some(writewaraq_doc::math::parse_linear(&linear))
}
