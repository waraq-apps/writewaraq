//! Bounded conversion from the shared Word model to WriteWaraq's app model.
//!
//! The model crates intentionally have independent Rust types. Convert document stories a
//! paragraph at a time, recursively through tables, so a large document never needs a second
//! serialized copy of its complete body in memory. Embedded media and opaque streams are moved
//! directly because both models use the same `Arc<Vec<u8>>` representation.

use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::DocbinError;

fn convert<T, U>(value: T) -> Result<U, DocbinError>
where
    T: Serialize,
    U: DeserializeOwned,
{
    let bytes = serde_json::to_vec(&value).map_err(|error| DocbinError::Malformed(format!("shared model conversion: {error}")))?;
    drop(value);
    serde_json::from_slice(&bytes).map_err(|error| DocbinError::Malformed(format!("shared model conversion: {error}")))
}

fn blocks(source: waraq_wordmodel::Blocks) -> Result<writewaraq_doc::Blocks, DocbinError> {
    source
        .into_iter()
        .map(|block| {
            let block = Arc::try_unwrap(block).unwrap_or_else(|shared| (*shared).clone());
            block_value(block).map(Arc::new)
        })
        .collect()
}

fn block_value(source: waraq_wordmodel::Block) -> Result<writewaraq_doc::Block, DocbinError> {
    match source {
        waraq_wordmodel::Block::Para(paragraph) => paragraph_value(paragraph).map(writewaraq_doc::Block::Para),
        waraq_wordmodel::Block::Table(table) => table_value(table).map(writewaraq_doc::Block::Table),
    }
}

fn paragraph_value(source: waraq_wordmodel::para::Paragraph) -> Result<writewaraq_doc::para::Paragraph, DocbinError> {
    let waraq_wordmodel::para::Paragraph { text, runs, props, mark, objects, section, .. } = source;
    let mut paragraph = writewaraq_doc::para::Paragraph::new();
    paragraph.text = text;
    paragraph.runs =
        runs.into_iter().map(|run| Ok(writewaraq_doc::para::Run { len: run.len, props: convert(run.props)? })).collect::<Result<_, DocbinError>>()?;
    paragraph.props = convert(props)?;
    paragraph.mark = convert(mark)?;
    paragraph.objects = objects.into_iter().map(object_value).collect::<Result<_, _>>()?;
    paragraph.section = section.map(|section| convert(*section).map(Box::new)).transpose()?;
    Ok(paragraph)
}

fn object_value(source: waraq_wordmodel::para::InlineObject) -> Result<writewaraq_doc::para::InlineObject, DocbinError> {
    use waraq_wordmodel::para::InlineObject as Source;
    use writewaraq_doc::para::InlineObject as Target;

    match source {
        Source::Group { w, h, float, ch_w, ch_h, children, canvas } => Ok(Target::Group {
            w,
            h,
            float: convert(float)?,
            ch_w,
            ch_h,
            children: children.into_iter().map(group_child_value).collect::<Result<_, _>>()?,
            canvas: canvas.map(convert).transpose()?,
        }),
        other => convert(other),
    }
}

fn group_child_value(source: waraq_wordmodel::para::GroupChild) -> Result<writewaraq_doc::para::GroupChild, DocbinError> {
    Ok(writewaraq_doc::para::GroupChild { x: source.x, y: source.y, obj: object_value(source.obj)? })
}

fn table_value(source: waraq_wordmodel::table::Table) -> Result<writewaraq_doc::table::Table, DocbinError> {
    Ok(writewaraq_doc::table::Table {
        props: convert(source.props)?,
        grid: source.grid,
        rows: source.rows.into_iter().map(row_value).collect::<Result<_, _>>()?,
        controls: convert(source.controls)?,
    })
}

fn row_value(source: waraq_wordmodel::table::Row) -> Result<writewaraq_doc::table::Row, DocbinError> {
    Ok(writewaraq_doc::table::Row {
        props: convert(source.props)?,
        cells: source.cells.into_iter().map(cell_value).collect::<Result<_, _>>()?,
        controls: convert(source.controls)?,
    })
}

fn cell_value(source: waraq_wordmodel::table::Cell) -> Result<writewaraq_doc::table::Cell, DocbinError> {
    Ok(writewaraq_doc::table::Cell { props: convert(source.props)?, blocks: blocks(source.blocks)?, controls: convert(source.controls)? })
}

fn part_value(source: waraq_wordmodel::Part) -> Result<writewaraq_doc::Part, DocbinError> {
    Ok(writewaraq_doc::Part { kind: convert(source.kind)?, blocks: blocks(source.blocks)?, body: convert(source.body)? })
}

fn glossary_value(source: waraq_wordmodel::BuildingBlock) -> Result<writewaraq_doc::BuildingBlock, DocbinError> {
    Ok(writewaraq_doc::BuildingBlock {
        name: source.name,
        gallery: source.gallery,
        category: source.category,
        description: source.description,
        guid: source.guid,
        style: source.style,
        types: source.types,
        behaviors: source.behaviors,
        blocks: blocks(source.blocks)?,
    })
}

/// Converts the shared reader's model without copying the full document or its embedded media.
///
/// The DOC reader leaves WriteWaraq-only transient fit state, editor fragments, and style change
/// annotations at their defaults; the persistent document fields are transferred here. Body and
/// table-cell stories are mapped one paragraph at a time, while shared media buffers are moved.
pub fn from_shared_model(source: waraq_wordmodel::Document) -> Result<writewaraq_doc::Document, DocbinError> {
    let waraq_wordmodel::Document {
        body,
        last_section,
        parts,
        styles,
        numbering,
        comments,
        revisions,
        settings,
        core,
        sources,
        custom_props,
        footnote_separators,
        endnote_separators,
        media,
        passthrough,
        glossary,
        ..
    } = source;

    let mut document = writewaraq_doc::Document::new();
    document.body = blocks(body)?;
    document.last_section = convert(last_section)?;
    document.parts = parts.into_iter().map(|(id, part)| Ok((id, part_value(part)?))).collect::<Result<_, DocbinError>>()?;
    document.styles = Arc::new(convert((*styles).clone())?);
    document.numbering = Arc::new(convert((*numbering).clone())?);
    document.comments = convert(comments)?;
    document.revisions = convert(revisions)?;
    document.settings = convert(settings)?;
    document.core = convert(core)?;
    document.sources = convert(sources)?;
    document.custom_props = convert(custom_props)?;
    document.footnote_separators = convert(footnote_separators)?;
    document.endnote_separators = convert(endnote_separators)?;
    document.media = media;
    document.passthrough = passthrough;
    document.glossary = glossary.into_iter().map(glossary_value).collect::<Result<_, _>>()?;
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridges_nested_stories_and_moves_media_without_copying() {
        let mut source = waraq_wordmodel::Document::new();
        let long_text = "x".repeat(4 << 20);
        let mut body_para = waraq_wordmodel::para::Paragraph::with_text(&long_text, Default::default());
        body_para.objects.push(waraq_wordmodel::para::InlineObject::Group {
            w: 32.0,
            h: 24.0,
            float: Default::default(),
            ch_w: 64.0,
            ch_h: 48.0,
            children: vec![waraq_wordmodel::para::GroupChild {
                link: None,
                x: 4.0,
                y: 6.0,
                obj: waraq_wordmodel::para::InlineObject::Field {
                    instr: "PAGE".into(),
                    result: "7".into(),
                    locked: true,
                    dirty: false,
                    code: false,
                    form: String::new(),
                },
            }],
            canvas: None,
        });
        let cell = waraq_wordmodel::table::Cell::with_text("nested cell");
        let table = waraq_wordmodel::table::Table {
            rows: vec![waraq_wordmodel::table::Row { cells: vec![cell], ..Default::default() }],
            ..Default::default()
        };
        source.body = vec![Arc::new(waraq_wordmodel::Block::Para(body_para)), Arc::new(waraq_wordmodel::Block::Table(table))];
        source.parts.insert(
            12,
            waraq_wordmodel::Part {
                kind: waraq_wordmodel::PartKind::TextBox,
                blocks: vec![waraq_wordmodel::para_block(waraq_wordmodel::para::Paragraph::with_text("part story", Default::default()))],
                ..Default::default()
            },
        );
        source.settings.compat_mode = Some(11);
        let image = Arc::new(vec![0x5a; 1 << 20]);
        source.media.insert("image1.png".into(), image.clone());

        let document = from_shared_model(source).expect("model conversion");
        assert_eq!(document.body.len(), 2);
        assert_eq!(document.body[0].as_para().map(|p| p.text.as_str()), Some(long_text.as_str()));
        let group = match &document.body[0].as_para().expect("paragraph").objects[0] {
            writewaraq_doc::para::InlineObject::Group { children, ch_w, .. } => {
                assert_eq!(*ch_w, 64.0);
                children
            }
            other => panic!("expected grouped object, got {other:?}"),
        };
        assert_eq!((group[0].x, group[0].y), (4.0, 6.0));
        assert!(
            matches!(&group[0].obj, writewaraq_doc::para::InlineObject::Field { instr, result, locked: true, .. } if instr == "PAGE" && result == "7")
        );
        let table = document.body[1].as_table().expect("table block");
        assert_eq!(table.rows[0].cells[0].blocks[0].as_para().map(|p| p.text.as_str()), Some("nested cell"));
        assert_eq!(document.parts[&12].blocks[0].as_para().map(|p| p.text.as_str()), Some("part story"));
        assert_eq!(document.settings.compat_mode, 11);
        assert!(Arc::ptr_eq(document.media.get("image1.png").expect("moved media"), &image));
        assert!(document.fit_state.is_none());
    }
}
