//! LaTeX (`.tex`) import and export via `waraq-latex`.

use writewaraq_doc::{Document, SectionProps};

pub use waraq_latex::{escape_text, latex_to_linear, linear_to_latex};

use crate::{from_shared, to_shared};

pub fn import(bytes: &[u8]) -> Result<Document, String> {
    from_shared(waraq_latex::import(bytes))
}

pub fn import_on(bytes: &[u8], page: &SectionProps) -> Result<Document, String> {
    let mut d = import(bytes)?;
    d.last_section = page.clone();
    Ok(d)
}

pub fn parse(text: &str) -> waraq_flow::Flow {
    waraq_latex::parse(text)
}

pub fn export(doc: &Document) -> Result<String, String> {
    Ok(waraq_latex::export(&to_shared(doc)?))
}
