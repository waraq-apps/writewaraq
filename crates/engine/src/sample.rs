//! Built-in sample documents and templates (original text, generated in code).

use std::sync::Arc;
use writewaraq_doc::para::InlineObject;
use writewaraq_doc::props::{Align, Border, BorderStyle, Borders, CharProps, NumRef, Rgb, TabAlign, TabLeader, TabStop, TextColor};
use writewaraq_doc::{Block, Document, ListKind, Paragraph, PartKind, Table, para_block};

fn para(text: &str) -> Paragraph {
    Paragraph::with_text(text, CharProps::default())
}

fn styled(text: &str, style: &str) -> Paragraph {
    para(text).styled(style)
}

/// Append text with formatting to a paragraph.
fn add(p: &mut Paragraph, text: &str, props: CharProps) {
    let at = p.len();
    let _ = p.insert_text(at, text, &props);
}

fn bold() -> CharProps {
    CharProps { bold: Some(true), ..Default::default() }
}
fn italic() -> CharProps {
    CharProps { italic: Some(true), ..Default::default() }
}

/// The showcase document: a short studio handbook with headings, lists, a table, a quote,
/// a footer with page numbers.
pub fn sample_document() -> Document {
    let mut d = Document::new();
    d.core.title = "The Open Studio Handbook".into();
    d.core.creator = "WriteWaraq".into();
    let mut b: Vec<Block> = Vec::new();
    b.push(Block::Para(styled("The Open Studio Handbook", "Title")));
    b.push(Block::Para(styled("How a small community of makers shares space, tools and time", "Subtitle")));
    let mut intro = para("Every Thursday evening the old print shop on Alder Street fills with people who make things. ");
    add(&mut intro, "Painters", bold());
    add(&mut intro, " set up by the north windows, ", CharProps::default());
    add(&mut intro, "letterpress", italic());
    add(
        &mut intro,
        " regulars claim the back room, and somebody always brings bread. This handbook collects what we have learned about running a shared studio: the routines that keep it pleasant, the tools we pool, and the small agreements that let thirty strangers become a crew.",
        CharProps::default(),
    );
    b.push(Block::Para(intro));
    b.push(Block::Para(styled("Why share a studio?", "Heading1")));
    b.push(Block::Para(para("Rent is the obvious reason, but it is not the best one. A shared room puts your work next to work you would never have seen otherwise. A ceramicist explains glaze chemistry to a comic artist; a photographer borrows a weaver's loom for a still life. The cross-talk is the point.")));
    let mut quote = styled("A studio is a place where unfinished things are welcome.", "Quote");
    quote.props.space_before = Some(12.0);
    b.push(Block::Para(quote));
    b.push(Block::Para(styled("What we agree on", "Heading2")));
    let mut num = (*d.numbering).clone();
    let bullets = num.add_list(ListKind::Bullet);
    let steps = num.add_list(ListKind::Numbered);
    d.numbering = Arc::new(num);
    for (lead, rest) in [
        ("Clean as you go. ", "Leave a table the way you would like to find it."),
        ("Label what is yours. ", "Unlabelled supplies on the commons shelf are fair game."),
        ("Ask before you borrow. ", "Even from the shelf, a quick note helps everyone keep track."),
        ("Quiet hours ", "run from 9 to 11 on weekday mornings."),
    ] {
        let mut p = Paragraph::new().styled("ListParagraph");
        add(&mut p, lead, bold());
        add(&mut p, rest, CharProps::default());
        p.props.numbering = Some(NumRef { num: bullets, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Shared equipment", "Heading2")));
    b.push(Block::Para(para("The table below lists what the membership owns together and who keeps each item in working order.")));
    let rows = [
        ["Equipment", "Location", "Steward", "Booking"],
        ["Etching press", "Back room", "Mara O.", "Sign-up sheet"],
        ["Kiln (cone 10)", "Yard shed", "Theo P.", "48 h notice"],
        ["Large-format printer", "Front desk", "Ines R.", "Calendar"],
        ["Light table", "North windows", "Anyone", "First come"],
    ];
    let mut t = Table::new(rows.len(), 4, 468.0);
    t.props.style = Some("GridTable4AccentBlue".into());
    for (r, row) in rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = t.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                cell.blocks = vec![para_block(para(txt))];
            }
        }
    }
    if let Some(r) = t.rows.first_mut() {
        r.props.header = true;
    }
    b.push(Block::Table(t));
    b.push(Block::Para(styled("Opening the studio", "Heading2")));
    for s in [
        "Switch on the main breaker by the door.",
        "Open both skylights unless it is raining.",
        "Start the kettle. This step is not optional.",
        "Check the booking sheet for the kiln and press.",
    ] {
        let mut p = para(s).styled("ListParagraph");
        p.props.numbering = Some(NumRef { num: steps, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Membership", "Heading1")));
    let mut m = para("Membership is ");
    add(&mut m, "pay what you can", CharProps { bold: Some(true), color: Some(TextColor::Rgb(Rgb(0x15, 0x60, 0x82))), ..Default::default() });
    add(
        &mut m,
        ", reviewed every season. New members shadow a regular for their first two visits, and everyone takes one cleaning shift a month. If you have never made anything before, you are exactly who we hoped would show up.",
        CharProps::default(),
    );
    b.push(Block::Para(m));
    let mut h = para("Questions go to the front desk, or to the notice board by the sink. ");
    add(
        &mut h,
        "Visit the community board",
        CharProps { style: Some("Hyperlink".into()), link: Some("https://waraqapps.com/".into()), ..Default::default() },
    );
    add(&mut h, " for events.", CharProps::default());
    b.push(Block::Para(h));
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    // Footer: centred page number.
    let mut f = Paragraph::new().styled("Footer");
    f.props.align = Some(Align::Center);
    let _ = f.insert_object(
        0,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let fid = d.add_part(PartKind::Footer, vec![para_block(f)]);
    d.last_section.footers.default = Some(fid);
    let mut hd = styled("The Open Studio Handbook\t\tSpring edition", "Header");
    hd.props.borders = Some(Borders {
        bottom: Some(Border { style: BorderStyle::Single, width: 0.5, color: Some(Rgb(0xBF, 0xBF, 0xBF)), space: 4.0 }),
        ..Default::default()
    });
    let hid = d.add_part(PartKind::Header, vec![para_block(hd)]);
    d.last_section.headers.default = Some(hid);
    d
}

/// A right-to-left paragraph in `style` (empty for Normal).
fn ar(text: &str, style: &str) -> Block {
    let mut p = Paragraph::with_text(text, CharProps { rtl: Some(true), ..Default::default() });
    if !style.is_empty() {
        p = p.styled(style);
    }
    p.props.bidi = Some(true);
    Block::Para(p)
}

fn arabic(lines: &[(&str, &str)]) -> Document {
    let mut d = Document::new();
    d.body = lines.iter().map(|(text, style)| Arc::new(ar(text, style))).collect();
    d
}

/// «خطاب رسمي».
pub fn letter_ar() -> Document {
    arabic(&[
        ("خطاب رسمي", "Title"),
        ("الاسم · العنوان · البريد الإلكتروني", ""),
        ("التاريخ:", ""),
        ("السادة / الجهة المرسل إليها", ""),
        ("الموضوع:", ""),
        ("السلام عليكم ورحمة الله وبركاته،", ""),
        ("اكتب في الجملة الأولى سبب الخطاب، ثم فقرات قصيرة ومحددة، واختم بما تنتظره من المرسل إليه.", ""),
        ("وتفضلوا بقبول فائق الاحترام والتقدير.", ""),
        ("الاسم والتوقيع", ""),
    ])
}

/// «سيرة ذاتية».
pub fn resume_ar() -> Document {
    arabic(&[
        ("الاسم الكامل", "Title"),
        ("المسمى الوظيفي · البريد الإلكتروني · رقم الهاتف", ""),
        ("نبذة", "Heading1"),
        ("سطران يصفان خبرتك وما تبحث عنه.", ""),
        ("الخبرات", "Heading1"),
        ("المسمى الوظيفي، جهة العمل (من – إلى)", ""),
        ("أهم المهام والإنجازات.", ""),
        ("التعليم", "Heading1"),
        ("المؤهل، الجامعة، سنة التخرج", ""),
        ("المهارات", "Heading1"),
        ("المهارة الأولى · المهارة الثانية · المهارة الثالثة", ""),
    ])
}

/// «تقرير».
pub fn report_ar() -> Document {
    arabic(&[
        ("عنوان التقرير", "Title"),
        ("العنوان الفرعي أو التاريخ", "Subtitle"),
        ("الملخص", "Heading1"),
        ("لخّص النتائج في جملتين أو ثلاث.", ""),
        ("الخلفية", "Heading1"),
        ("صف السياق والسؤال الذي يجيب عنه التقرير.", ""),
        ("النتائج", "Heading1"),
        ("اشرح الأدلة.", ""),
        ("التوصيات", "Heading1"),
        ("اذكر الخطوات التالية.", ""),
    ])
}

/// «مذكرة داخلية».
pub fn memo_ar() -> Document {
    arabic(&[
        ("مذكرة داخلية", "Title"),
        ("إلى:", ""),
        ("من:", ""),
        ("التاريخ:", ""),
        ("الموضوع:", ""),
        ("الغرض", "Heading1"),
        ("اذكر سبب المذكرة في جملة واحدة.", ""),
        ("التفاصيل", "Heading1"),
        ("اعرض المعلومات التي يحتاجها القارئ.", ""),
        ("المطلوب", "Heading1"),
        ("حدّد الإجراء المطلوب وموعده.", ""),
    ])
}

/// An internal memo.
pub fn memo() -> Document {
    let mut d = Document::new();
    let b: Vec<Block> = [
        ("Memo", "Title"),
        ("To:", ""),
        ("From:", ""),
        ("Date:", ""),
        ("Subject:", ""),
        ("Purpose", "Heading1"),
        ("State why you are writing in one sentence.", ""),
        ("Details", "Heading1"),
        ("Give the reader what they need to know.", ""),
        ("Action needed", "Heading1"),
        ("Say what should happen, and by when.", ""),
    ]
    .iter()
    .map(|(text, style)| Block::Para(if style.is_empty() { para(text) } else { styled(text, style) }))
    .collect();
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// A block-style letter.
pub fn letter() -> Document {
    let mut d = Document::new();
    let lines: Vec<Paragraph> = vec![
        styled("Your Name", "Title"),
        para("123 Your Street · City, ST 00000 · you@example.com"),
        para(""),
        para(&crate::cmd::insert::format_date("MMMM d, yyyy")),
        para(""),
        para("Recipient Name"),
        para("Title, Company"),
        para("Street Address"),
        para(""),
        para("Dear Recipient,"),
        para(
            "Start with a sentence that says why you are writing. Keep paragraphs short and specific, and close with what you would like to happen next.",
        ),
        para("Thank you for your time."),
        para("Sincerely,"),
        para(""),
        para("Your Name"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// A one-page résumé.
pub fn resume() -> Document {
    let mut d = Document::new();
    let mut b: Vec<Block> =
        vec![Block::Para(styled("Alex Rivera", "Title")), Block::Para(para("Illustrator · alex@example.com · portfolio.example.com"))];
    for (head, items) in [
        ("Experience", vec![("Lead Illustrator, Harbor Books", "2021 – present"), ("Freelance Illustrator", "2016 – 2021")]),
        ("Education", vec![("BFA Illustration, Coastal College of Art", "2016")]),
        ("Skills", vec![("Ink, gouache, digital painting, book layout, lettering", "")]),
    ] {
        b.push(Block::Para(styled(head, "Heading1")));
        for (what, when) in items {
            let mut p = para(what);
            p.props.tabs = Some(vec![TabStop { pos: 468.0, align: TabAlign::Right, leader: TabLeader::None }]);
            if !when.is_empty() {
                add(&mut p, &format!("\t{when}"), italic());
            }
            b.push(Block::Para(p));
        }
    }
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// A report with a cover heading and sections.
pub fn report() -> Document {
    let mut d = Document::new();
    let b: Vec<Block> = vec![
        Block::Para(styled("Report Title", "Title")),
        Block::Para(styled("Subtitle or date", "Subtitle")),
        Block::Para(styled("Summary", "Heading1")),
        Block::Para(para("Summarise the findings in two or three sentences.")),
        Block::Para(styled("Background", "Heading1")),
        Block::Para(para("Describe the context and the question the report answers.")),
        Block::Para(styled("Findings", "Heading1")),
        Block::Para(styled("First finding", "Heading2")),
        Block::Para(para("Explain the evidence.")),
        Block::Para(styled("Recommendations", "Heading1")),
        Block::Para(para("List what should happen next.")),
    ];
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_valid() {
        assert_eq!(sample_document().word_count(), 361);
        for d in [sample_document(), letter(), resume(), report()] {
            assert!(d.word_count() > 5);
            let l = writewaraq_layout::layout(&d, &mut writewaraq_layout::LayoutCache::new(), &Default::default());
            assert!(!l.pages.is_empty());
        }
    }
}
