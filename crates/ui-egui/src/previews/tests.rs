use super::*;

/// #817: equation pictures were black on white; they are now an ink mask (white, transparent paper).
#[test]
fn math_pictures_are_ink_masks() {
    use writewaraq_doc::math::parse_linear;
    let img = math_image(&parse_linear("x/y"), false, 12.0, 40.0, 34.0, 1.0).expect("renders");
    assert!(img.pixels.iter().any(|p| p.a() == 0), "paper is transparent");
    assert!(img.pixels.iter().any(|p| p.a() > 0), "ink is kept");
    assert!(img.pixels.iter().all(|p| *p == egui::Color32::from_white_alpha(p.a())), "ink is white, to be tinted");
}

#[test]
fn ink_mask_keeps_the_ink_and_drops_the_paper() {
    let mut img = egui::ColorImage::new([3, 1], vec![egui::Color32::WHITE, egui::Color32::BLACK, egui::Color32::from_gray(128)]);
    ink_mask(&mut img);
    assert_eq!(img.pixels[0].a(), 0, "paper becomes transparent");
    assert_eq!(img.pixels[1], egui::Color32::from_white_alpha(255), "full ink stays opaque");
    assert_eq!(img.pixels[2].a(), 127, "antialiased ink keeps its coverage");
}

/// #5957: a style drawn in a fallback face before its font was installed is drawn again once a font is
/// added: the style revision follows the font generation.
#[test]
fn the_style_revision_follows_the_font_generation() {
    let mut app = WordApp::new(writewaraq_engine::Session::new(Document::new()), Default::default());
    let before = style_revision(&mut app, Mode::Light);
    assert_eq!(before, style_revision(&mut app, Mode::Light), "the same inputs keep the pictures");
    // Source Sans 3 renamed (same length), so the font is new to the database.
    let mut data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/SourceSans3-Regular.ttf")).unwrap();
    let utf16 = |s: &str| s.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<u8>>();
    for (from, to) in [(utf16("Source Sans 3"), utf16("Revprobe Sans")), (b"Source Sans 3".to_vec(), b"Revprobe Sans".to_vec())] {
        let mut i = 0;
        while let Some(at) = data[i..].windows(from.len()).position(|w| w == from) {
            data[i + at..i + at + to.len()].copy_from_slice(&to);
            i += at + to.len();
        }
    }
    // `add_font` adds faces quietly; `add_document_fonts` is the path that bumps the generation, as a document's
    // embedded fonts do.
    assert!(writewaraq_fonts::FontDb::global().add_document_fonts(vec![(data, "Revprobe Sans".to_string())]) > 0, "the font is added");
    assert_ne!(before, style_revision(&mut app, Mode::Light), "a new font draws the previews again");
}

#[test]
fn font_sample_shows_small_caps_and_the_script_mark() {
    let white = writewaraq_doc::Rgb(255, 255, 255);
    let plain = CharProps { size: Some(20.0), ..Default::default() };
    let draw = |p: &CharProps, mark, dark| font_sample("AaBbYyZz", p, mark, (200.0, 40.0, 1.0), white, dark).map(|i| i.pixels);
    let small = CharProps { small_caps: Some(true), ..plain.clone() };
    assert_ne!(draw(&plain, None, false), draw(&small, None, false), "small caps change the sample");
    let sup = Some(writewaraq_doc::props::VertAlign::Superscript);
    assert_ne!(draw(&plain, None, false), draw(&plain, sup, false), "the mark is drawn");
    assert_ne!(draw(&plain, None, false), draw(&plain, None, true), "Switch Modes transforms the preview");
}

/// #7975: a symbol in the Equation tab's strip reads in its tile, not as a speck. The real tile is 24 x 52 pt and the
/// picture is fitted into it, so the ink as shown spans a third of the tile's width; wide arrows and operators keep
/// their whole ink inside the picture (no clipping).
#[test]
fn symbol_thumbnails_read_in_the_strips_real_tiles() {
    let tile = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(24.0, 52.0));
    for c in ['=', '+', '\u{221E}', '\u{00B1}', '\u{27F9}', '\u{27FA}', '\u{27F7}', '\u{2230}'] {
        let source = crate::equation_tab::symbol_source(c, Color32::WHITE);
        let size = source.size_for(&cell_request(tile, 1.0));
        let img = source.image(size.x, size.y, 1.0).expect("renders");
        let [w, h] = img.size;
        let inked: Vec<(usize, usize)> = (0..w * h).filter(|i| img.pixels[*i].a() > 64).map(|i| (i % w, i / w)).collect();
        let (lo, hi) = (inked.iter().map(|p| p.0).min().unwrap_or(0), inked.iter().map(|p| p.0).max().unwrap_or(0));
        let fit = (tile.width() / w as f32).min(tile.height() / h as f32);
        let shown = (hi - lo + 1) as f32 * fit;
        assert!(shown * 3.0 >= tile.width(), "{c} is a speck: {shown} pt wide in a {} pt tile", tile.width());
        assert!(lo > 0 && hi + 1 < w, "{c} touches the picture's edge ({lo}..{hi} of {w})");
    }
}

/// 0.20.15: Insert › Equation's ready-made equations were cut at the picture's top and bottom (the quadratic formula's
/// denominator, the power series' first term) and the structure galleries' tiles could be: the fit only measured the
/// width. Every built-in equation and every structure tile, at 100% and 150%, keeps its ink clear of all four edges,
/// and the built-ins are not shrunk to specks to get there.
#[test]
fn equation_gallery_pictures_are_never_cut() {
    use writewaraq_engine::math_gallery::{BUILT_INS, STRUCTURES};
    let rows = |img: &egui::ColorImage| {
        let [w, h] = img.size;
        let r: Vec<usize> = (0..h).filter(|&y| (0..w).any(|x| img.pixels[y * w + x].a() > 64)).collect();
        (r.first().copied().unwrap_or(0), r.last().copied().unwrap_or(0))
    };
    for ppp in [1.0_f32, 1.5] {
        let [bw, bh] = crate::equation_tab::BUILTIN_SHAPE.map(f32::from);
        for (id, _, linear) in BUILT_INS {
            let img = crate::equation_tab::builtin_source(linear, Color32::WHITE).image(bw, bh, ppp).expect("renders");
            assert_eq!(ink_room(&img), None, "built-in {id} at {ppp}: its ink reaches the picture's edge");
            let (top, bottom) = rows(&img);
            assert!((bottom - top + 1) as f32 >= 8.0 * ppp, "built-in {id} at {ppp}: shrunk to {} pixels tall", bottom - top + 1);
        }
        for g in STRUCTURES {
            for (name, templates) in g.sections {
                let wide = name.starts_with("Common") || templates.iter().all(|t| !t.linear.contains('⬚')) && templates.len() <= 3;
                let (shape, pt) = if wide { ([79_u16, 30_u16], 13.0) } else { ([15, 14], 14.0) };
                // The tile is drawn about 30 points on its long side in the menu.
                let long = if wide { 79.0 } else { 30.0 };
                let (w, h) = if shape[0] >= shape[1] { (long, long * f32::from(shape[1]) / f32::from(shape[0])) } else { (long * f32::from(shape[0]) / f32::from(shape[1]), long) };
                for t in templates.iter() {
                    let img = MathSource::new(t.nodes(), true, pt, shape, Color32::WHITE).fitted().image(w, h, ppp).expect("renders");
                    assert_eq!(ink_room(&img), None, "{} › {name} › {} at {ppp}: its ink reaches the picture's edge", g.id, t.id);
                }
            }
        }
    }
}
