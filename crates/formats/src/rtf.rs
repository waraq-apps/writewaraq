//! Rich Text Format (`.rtf`) import and export via `waraq-rtf`.

use writewaraq_doc::Document;

use crate::{from_shared, to_shared};

pub fn import(bytes: &[u8]) -> Result<Document, String> {
    let shared = waraq_rtf::doc::import(bytes)?;
    from_shared(shared)
}

pub fn parse(bytes: &[u8]) -> Result<crate::model::Flow, String> {
    let shared = waraq_rtf::doc::import(bytes)?;
    Ok(waraq_flow::from_doc(&shared))
}

pub fn export(doc: &Document) -> Result<String, String> {
    Ok(waraq_rtf::doc::export(&to_shared(doc)?))
}
