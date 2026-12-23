//! The Waraq family's shared icon set (`waraq-icons`) as value glyphs.
//!
//! The framework's SVG set draws white shapes and tints them, so a coloured icon with gradients cannot go
//! through it. A shared icon is rasterised here from the set's own SVG text (the size, theme and layout
//! direction decide which file) and painted as a picture. Only the commands in [`MAP`] use it; every other
//! command keeps the app's own drawing until the set has an icon for it.

use std::collections::HashMap;

use waraq::svg::tree::draw::{resvg, tiny_skia};
use waraq::ui::primitives::Glyph;
use waraq::ui::style::{UiTokens, rgba_color};
use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions};

/// One shared icon, by id.
#[derive(waraq::ui::contract::MemoProps)]
pub(crate) struct Shared {
    id: &'static str,
}

/// The shared ids this app draws, one value glyph each.
pub(super) static SHARED: &[Shared] = &[
    Shared { id: "ai_chatgpt" },
    Shared { id: "ai_claude" },
    Shared { id: "ai_gemini" },
    Shared { id: "painter" },
    Shared { id: "grow" },
    Shared { id: "shrink" },
    Shared { id: "case" },
    Shared { id: "phonetic" },
    Shared { id: "strike" },
    Shared { id: "subscript" },
    Shared { id: "superscript" },
    Shared { id: "charborder" },
    Shared { id: "enclose" },
    Shared { id: "effects" },
    Shared { id: "outline" },
    Shared { id: "multilevel" },
    Shared { id: "pilcrow" },
    Shared { id: "text_ltr" },
    Shared { id: "text_rtl" },
    Shared { id: "line_spacing" },
    Shared { id: "borders" },
    Shared { id: "border_bottom" },
    Shared { id: "border_top" },
    Shared { id: "border_left" },
    Shared { id: "border_right" },
    Shared { id: "border_none" },
    Shared { id: "border_all" },
    Shared { id: "border_outside" },
    Shared { id: "border_inside" },
    Shared { id: "horizontal_line" },
    Shared { id: "styles" },
    Shared { id: "replace" },
    Shared { id: "select" },
    Shared { id: "size" },
    Shared { id: "cover_page" },
    Shared { id: "page_break" },
    Shared { id: "canvas" },
    Shared { id: "icons" },
    Shared { id: "smart_art" },
    Shared { id: "cross_ref" },
    Shared { id: "quick_parts" },
    Shared { id: "word_art" },
    Shared { id: "drop_cap" },
    Shared { id: "signature" },
    Shared { id: "date_time" },
    Shared { id: "object" },
    Shared { id: "symbol" },
    Shared { id: "position" },
    Shared { id: "header" },
    Shared { id: "footer" },
    Shared { id: "page_number" },
    Shared { id: "align" },
    Shared { id: "text_direction" },
    Shared { id: "margins" },
    Shared { id: "orientation" },
    Shared { id: "breaks" },
    Shared { id: "line_numbers" },
    Shared { id: "hyphenation" },
    Shared { id: "fit_one_page" },
    Shared { id: "bring_forward" },
    Shared { id: "send_backward" },
    Shared { id: "selection_pane" },
    Shared { id: "wrap_text" },
    Shared { id: "rotate" },
    Shared { id: "group" },
    Shared { id: "toc" },
    Shared { id: "add_text" },
    Shared { id: "footnote" },
    Shared { id: "endnote" },
    Shared { id: "next_footnote" },
    Shared { id: "show_notes" },
    Shared { id: "researcher" },
    Shared { id: "citation" },
    Shared { id: "sources" },
    Shared { id: "bibliography" },
    Shared { id: "caption" },
    Shared { id: "table_of_figures" },
    Shared { id: "index" },
    Shared { id: "mark_entry" },
    Shared { id: "table_of_authorities" },
    Shared { id: "mark_citation" },
    Shared { id: "add_note" },
    Shared { id: "past_citation" },
    Shared { id: "doc_prefs" },
    Shared { id: "unlink_citations" },
    Shared { id: "thesaurus" },
    Shared { id: "word_count" },
    Shared { id: "read_aloud" },
    Shared { id: "accessibility" },
    Shared { id: "language" },
    Shared { id: "prev_comment" },
    Shared { id: "next_comment" },
    Shared { id: "show_comments" },
    Shared { id: "track_changes" },
    Shared { id: "markup" },
    Shared { id: "reviewing_pane" },
    Shared { id: "accept" },
    Shared { id: "reject" },
    Shared { id: "prev_change" },
    Shared { id: "next_change" },
    Shared { id: "compare" },
    Shared { id: "hide_ink" },
    Shared { id: "envelope" },
    Shared { id: "labels" },
    Shared { id: "mail_merge" },
    Shared { id: "recipients" },
    Shared { id: "merge_field" },
    Shared { id: "highlight_fields" },
    Shared { id: "address_block" },
    Shared { id: "greeting_line" },
    Shared { id: "rules" },
    Shared { id: "match_fields" },
    Shared { id: "first" },
    Shared { id: "previous" },
    Shared { id: "next" },
    Shared { id: "last" },
    Shared { id: "check_errors" },
    Shared { id: "finish" },
    Shared { id: "add_pen" },
    Shared { id: "add_shape" },
    Shared { id: "align_text" },
    Shared { id: "alt_text" },
    Shared { id: "arrange_all" },
    Shared { id: "autofit" },
    Shared { id: "border_painter" },
    Shared { id: "cell_align" },
    Shared { id: "cell_margins" },
    Shared { id: "change_chart_type" },
    Shared { id: "chart_data" },
    Shared { id: "chart_title" },
    Shared { id: "chevron_left" },
    Shared { id: "chevron_right" },
    Shared { id: "colors" },
    Shared { id: "combine" },
    Shared { id: "crop" },
    Shared { id: "dark_mode" },
    Shared { id: "data_labels" },
    Shared { id: "demote" },
    Shared { id: "design_mode" },
    Shared { id: "distribute_cols" },
    Shared { id: "distribute_rows" },
    Shared { id: "document_template" },
    Shared { id: "draft" },
    Shared { id: "draw" },
    Shared { id: "draw_table" },
    Shared { id: "effects_design" },
    Shared { id: "equation" },
    Shared { id: "eraser" },
    Shared { id: "file" },
    Shared { id: "focus" },
    Shared { id: "folder" },
    Shared { id: "fontdialog" },
    Shared { id: "fonts" },
    Shared { id: "formula" },
    Shared { id: "full_screen" },
    Shared { id: "gridlines" },
    Shared { id: "help" },
    Shared { id: "highlight_no_color" },
    Shared { id: "immersive" },
    Shared { id: "indent_left" },
    Shared { id: "indent_right" },
    Shared { id: "ink_to_math" },
    Shared { id: "ink_to_shape" },
    Shared { id: "insert_above" },
    Shared { id: "insert_below" },
    Shared { id: "insert_left" },
    Shared { id: "insert_right" },
    Shared { id: "interface_theme" },
    Shared { id: "lasso" },
    Shared { id: "launcher" },
    Shared { id: "legend" },
    Shared { id: "macros" },
    Shared { id: "markdown_source" },
    Shared { id: "merge" },
    Shared { id: "more" },
    Shared { id: "multiple_pages" },
    Shared { id: "new_window" },
    Shared { id: "one_page" },
    Shared { id: "outline_body" },
    Shared { id: "outline_collapse" },
    Shared { id: "outline_demote" },
    Shared { id: "outline_down" },
    Shared { id: "outline_expand" },
    Shared { id: "outline_promote" },
    Shared { id: "outline_top" },
    Shared { id: "outline_up" },
    Shared { id: "page_borders" },
    Shared { id: "page_color" },
    Shared { id: "page_width" },
    Shared { id: "para_spacing" },
    Shared { id: "pen" },
    Shared { id: "pencil" },
    Shared { id: "print_layout" },
    Shared { id: "promote" },
    Shared { id: "properties" },
    Shared { id: "protect" },
    Shared { id: "read_mode" },
    Shared { id: "repeat_header" },
    Shared { id: "replay" },
    Shared { id: "replay_forward" },
    Shared { id: "replay_pause" },
    Shared { id: "replay_play" },
    Shared { id: "replay_rewind" },
    Shared { id: "reset_graphic" },
    Shared { id: "row_height" },
    Shared { id: "ruler" },
    Shared { id: "save_as" },
    Shared { id: "screenshot" },
    Shared { id: "select_table" },
    Shared { id: "set_default" },
    Shared { id: "shading" },
    Shared { id: "shape_effects" },
    Shared { id: "side_by_side" },
    Shared { id: "side_to_side" },
    Shared { id: "smart_art_colors" },
    Shared { id: "smart_art_layouts" },
    Shared { id: "space_after" },
    Shared { id: "space_before" },
    Shared { id: "split" },
    Shared { id: "split_cells" },
    Shared { id: "split_table" },
    Shared { id: "square" },
    Shared { id: "step_back" },
    Shared { id: "step_forward" },
    Shared { id: "styles_pane" },
    Shared { id: "switch_windows" },
    Shared { id: "sync_scroll" },
    Shared { id: "table_style_options" },
    Shared { id: "table_styles" },
    Shared { id: "text_box_link" },
    Shared { id: "text_box_unlink" },
    Shared { id: "text_fill" },
    Shared { id: "text_outline" },
    Shared { id: "text_pane" },
    Shared { id: "themes" },
    Shared { id: "thickness" },
    Shared { id: "to_text" },
    Shared { id: "transform" },
    Shared { id: "user" },
    Shared { id: "vertical" },
    Shared { id: "video" },
    Shared { id: "watermark" },
    Shared { id: "web_layout" },
    Shared { id: "zoom" },
    Shared { id: "zoom100" },
    Shared { id: "cc_rich_text" },
    Shared { id: "cc_plain_text" },
    Shared { id: "cc_picture" },
    Shared { id: "cc_gallery" },
    Shared { id: "cc_check_box" },
    Shared { id: "cc_combo_box" },
    Shared { id: "cc_drop_down" },
    Shared { id: "cc_date" },
    Shared { id: "cc_repeat" },
    Shared { id: "shape_line" },
    Shared { id: "shape_arrow" },
    Shared { id: "shape_rectangle" },
    Shared { id: "shape_rounded_rectangle" },
    Shared { id: "shape_ellipse" },
    Shared { id: "shape_triangle" },
    Shared { id: "shape_diamond" },
    Shared { id: "shape_star" },
    Shared { id: "shape_heart" },
    Shared { id: "shape_straight_connector" },
    Shared { id: "shape_straight_arrow_connector" },
    Shared { id: "shape_elbow_connector" },
    Shared { id: "shape_elbow_arrow_connector" },
    Shared { id: "shape_curved_connector" },
    Shared { id: "shape_curved_arrow_connector" },
    Shared { id: "update_table" },
    Shared { id: "update" },
    Shared { id: "delete_comment" },
    Shared { id: "restrict" },
    Shared { id: "block_authors" },
    Shared { id: "edit_recipients" },
    Shared { id: "preview" },
    Shared { id: "delete_table" },
    Shared { id: "export" },
    Shared { id: "recover" },
    Shared { id: "align_center" },
    Shared { id: "align_end" },
    Shared { id: "align_left" },
    Shared { id: "align_right" },
    Shared { id: "align_start" },
    Shared { id: "bold" },
    Shared { id: "bookmark" },
    Shared { id: "bullets" },
    Shared { id: "chart" },
    Shared { id: "check" },
    Shared { id: "chevron" },
    Shared { id: "clear_format" },
    Shared { id: "close" },
    Shared { id: "columns" },
    Shared { id: "comment" },
    Shared { id: "sparkle" },
    Shared { id: "copy" },
    Shared { id: "cut" },
    Shared { id: "find" },
    Shared { id: "delete" },
    Shared { id: "edit" },
    Shared { id: "eye" },
    Shared { id: "history" },
    Shared { id: "lock" },
    Shared { id: "refresh" },
    Shared { id: "settings" },
    Shared { id: "upload" },
    Shared { id: "font_color" },
    Shared { id: "highlight" },
    Shared { id: "home" },
    Shared { id: "indent" },
    Shared { id: "info" },
    Shared { id: "italic" },
    Shared { id: "justify" },
    Shared { id: "link" },
    Shared { id: "new" },
    Shared { id: "numbering" },
    Shared { id: "open" },
    Shared { id: "outdent" },
    Shared { id: "paste" },
    Shared { id: "picture" },
    Shared { id: "print" },
    Shared { id: "redo" },
    Shared { id: "save" },
    Shared { id: "shape" },
    Shared { id: "share" },
    Shared { id: "sort" },
    Shared { id: "spelling" },
    Shared { id: "table" },
    Shared { id: "textbox" },
    Shared { id: "underline" },
    Shared { id: "undo" },
    Shared { id: "warning" },
    Shared { id: "zoom_in" },
    Shared { id: "zoom_out" },
];

/// The app's icon name -> the shared id. Align Left and Align Right put the text on that side of the page in either
/// paragraph direction (`para.alignLeft` is visual, `Align::visual`): the set's physical `align_left`/`align_right`
/// (v1.7.1), which never mirror; see [`on_the_page`].
pub(super) static MAP: &[(&str, &str)] = &[
    ("ai_chatgpt", "ai_chatgpt"),
    ("ai_claude", "ai_claude"),
    ("ai_gemini", "ai_gemini"),
    ("painter", "painter"),
    ("grow", "grow"),
    ("shrink", "shrink"),
    ("case", "case"),
    ("phonetic", "phonetic"),
    ("strike", "strike"),
    ("subscript", "subscript"),
    ("superscript", "superscript"),
    ("charborder", "charborder"),
    ("enclose", "enclose"),
    ("effects", "effects"),
    ("outline", "outline"),
    ("multilevel", "multilevel"),
    ("pilcrow", "pilcrow"),
    ("textLtr", "text_ltr"),
    ("textRtl", "text_rtl"),
    ("lineSpacing", "line_spacing"),
    ("borders", "borders"),
    ("borderBottom", "border_bottom"),
    ("borderTop", "border_top"),
    ("borderLeft", "border_left"),
    ("borderRight", "border_right"),
    ("borderNone", "border_none"),
    ("borderAll", "border_all"),
    ("borderOutside", "border_outside"),
    ("borderInside", "border_inside"),
    ("horizontalLine", "horizontal_line"),
    ("styles", "styles"),
    ("replace", "replace"),
    ("select", "select"),
    ("size", "size"),
    ("coverPage", "cover_page"),
    ("pageBreak", "page_break"),
    ("canvas", "canvas"),
    ("icons", "icons"),
    ("smartArt", "smart_art"),
    ("crossRef", "cross_ref"),
    ("quickParts", "quick_parts"),
    ("wordArt", "word_art"),
    ("dropCap", "drop_cap"),
    ("signature", "signature"),
    ("dateTime", "date_time"),
    ("object", "object"),
    ("symbol", "symbol"),
    ("position", "position"),
    ("header", "header"),
    ("footer", "footer"),
    ("pageNumber", "page_number"),
    ("align", "align"),
    ("textDirection", "text_direction"),
    ("margins", "margins"),
    ("orientation", "orientation"),
    ("breaks", "breaks"),
    ("lineNumbers", "line_numbers"),
    ("hyphenation", "hyphenation"),
    ("fitOnePage", "fit_one_page"),
    ("bringForward", "bring_forward"),
    ("sendBackward", "send_backward"),
    ("selectionPane", "selection_pane"),
    ("wrapText", "wrap_text"),
    ("rotate", "rotate"),
    ("group", "group"),
    ("toc", "toc"),
    ("addText", "add_text"),
    ("footnote", "footnote"),
    ("endnote", "endnote"),
    ("nextFootnote", "next_footnote"),
    ("showNotes", "show_notes"),
    ("researcher", "researcher"),
    ("citation", "citation"),
    ("sources", "sources"),
    ("bibliography", "bibliography"),
    ("caption", "caption"),
    ("tableOfFigures", "table_of_figures"),
    ("index", "index"),
    ("markEntry", "mark_entry"),
    ("tableOfAuthorities", "table_of_authorities"),
    ("markCitation", "mark_citation"),
    ("addNote", "add_note"),
    ("pastCitation", "past_citation"),
    ("docPrefs", "doc_prefs"),
    ("unlinkCitations", "unlink_citations"),
    ("thesaurus", "thesaurus"),
    ("wordCount", "word_count"),
    ("readAloud", "read_aloud"),
    ("accessibility", "accessibility"),
    ("language", "language"),
    ("prevComment", "prev_comment"),
    ("nextComment", "next_comment"),
    ("showComments", "show_comments"),
    ("trackChanges", "track_changes"),
    ("markup", "markup"),
    ("reviewingPane", "reviewing_pane"),
    ("accept", "accept"),
    ("reject", "reject"),
    ("prevChange", "prev_change"),
    ("nextChange", "next_change"),
    ("compare", "compare"),
    ("hideInk", "hide_ink"),
    ("envelope", "envelope"),
    ("labels", "labels"),
    ("mailMerge", "mail_merge"),
    ("recipients", "recipients"),
    ("mergeField", "merge_field"),
    ("highlightFields", "highlight_fields"),
    ("addressBlock", "address_block"),
    ("greetingLine", "greeting_line"),
    ("rules", "rules"),
    ("matchFields", "match_fields"),
    ("first", "first"),
    ("previous", "previous"),
    ("next", "next"),
    ("last", "last"),
    ("checkErrors", "check_errors"),
    ("finish", "finish"),
    ("addPen", "add_pen"),
    ("addShape", "add_shape"),
    ("alignText", "align_text"),
    ("altText", "alt_text"),
    ("arrangeAll", "arrange_all"),
    ("autofit", "autofit"),
    ("borderPainter", "border_painter"),
    ("cellAlign", "cell_align"),
    ("cellMargins", "cell_margins"),
    ("changeChartType", "change_chart_type"),
    ("chartData", "chart_data"),
    ("chartTitle", "chart_title"),
    ("chevronLeft", "chevron_left"),
    ("chevronRight", "chevron_right"),
    ("colors", "colors"),
    ("combine", "combine"),
    ("crop", "crop"),
    ("darkMode", "dark_mode"),
    ("dataLabels", "data_labels"),
    ("demote", "demote"),
    ("designMode", "design_mode"),
    ("distributeCols", "distribute_cols"),
    ("distributeRows", "distribute_rows"),
    ("documentTemplate", "document_template"),
    ("draft", "draft"),
    ("draw", "draw"),
    ("drawTable", "draw_table"),
    ("effectsDesign", "effects_design"),
    ("equation", "equation"),
    ("eraser", "eraser"),
    ("file", "file"),
    ("focus", "focus"),
    ("folder", "folder"),
    ("fontdialog", "fontdialog"),
    ("fonts", "fonts"),
    ("formula", "formula"),
    ("fullScreen", "full_screen"),
    ("gridlines", "gridlines"),
    ("help", "help"),
    ("highlightNoColor", "highlight_no_color"),
    ("immersive", "immersive"),
    ("indentLeft", "indent_left"),
    ("indentRight", "indent_right"),
    ("inkToMath", "ink_to_math"),
    ("inkToShape", "ink_to_shape"),
    ("insertAbove", "insert_above"),
    ("insertBelow", "insert_below"),
    ("insertLeft", "insert_left"),
    ("insertRight", "insert_right"),
    ("interfaceTheme", "interface_theme"),
    ("lasso", "lasso"),
    ("launcher", "launcher"),
    ("legend", "legend"),
    ("macros", "macros"),
    ("markdownSource", "markdown_source"),
    ("merge", "merge"),
    ("more", "more"),
    ("multiplePages", "multiple_pages"),
    ("newWindow", "new_window"),
    ("onePage", "one_page"),
    ("outlineBody", "outline_body"),
    ("outlineCollapse", "outline_collapse"),
    ("outlineDemote", "outline_demote"),
    ("outlineDown", "outline_down"),
    ("outlineExpand", "outline_expand"),
    ("outlinePromote", "outline_promote"),
    ("outlineTop", "outline_top"),
    ("outlineUp", "outline_up"),
    ("pageBorders", "page_borders"),
    ("pageColor", "page_color"),
    ("pageWidth", "page_width"),
    ("paraSpacing", "para_spacing"),
    ("pen", "pen"),
    ("pencil", "pencil"),
    ("printLayout", "print_layout"),
    ("promote", "promote"),
    ("properties", "properties"),
    ("protect", "protect"),
    ("readMode", "read_mode"),
    ("repeatHeader", "repeat_header"),
    ("replay", "replay"),
    ("replayForward", "replay_forward"),
    ("replayPause", "replay_pause"),
    ("replayPlay", "replay_play"),
    ("replayRewind", "replay_rewind"),
    ("resetGraphic", "reset_graphic"),
    ("rowHeight", "row_height"),
    ("ruler", "ruler"),
    ("saveAs", "save_as"),
    ("screenshot", "screenshot"),
    ("selectTable", "select_table"),
    ("setDefault", "set_default"),
    ("shading", "shading"),
    ("shapeEffects", "shape_effects"),
    ("sideBySide", "side_by_side"),
    ("sideToSide", "side_to_side"),
    ("smartArtColors", "smart_art_colors"),
    ("smartArtLayouts", "smart_art_layouts"),
    ("spaceAfter", "space_after"),
    ("spaceBefore", "space_before"),
    ("split", "split"),
    ("splitCells", "split_cells"),
    ("splitTable", "split_table"),
    ("square", "square"),
    ("step_back", "step_back"),
    ("step_forward", "step_forward"),
    ("stylesPane", "styles_pane"),
    ("switchWindows", "switch_windows"),
    ("syncScroll", "sync_scroll"),
    ("tableStyleOptions", "table_style_options"),
    ("tableStyles", "table_styles"),
    ("textBoxLink", "text_box_link"),
    ("textBoxUnlink", "text_box_unlink"),
    ("textFill", "text_fill"),
    ("textOutline", "text_outline"),
    ("textPane", "text_pane"),
    ("themes", "themes"),
    ("thickness", "thickness"),
    ("toText", "to_text"),
    ("transform", "transform"),
    ("user", "user"),
    ("vertical", "vertical"),
    ("video", "video"),
    ("watermark", "watermark"),
    ("webLayout", "web_layout"),
    ("zoom", "zoom"),
    ("zoom100", "zoom100"),
    ("ccRichText", "cc_rich_text"),
    ("ccPlainText", "cc_plain_text"),
    ("ccPicture", "cc_picture"),
    ("ccGallery", "cc_gallery"),
    ("ccCheckBox", "cc_check_box"),
    ("ccComboBox", "cc_combo_box"),
    ("ccDropDown", "cc_drop_down"),
    ("ccDate", "cc_date"),
    ("ccRepeat", "cc_repeat"),
    ("shape.line", "shape_line"),
    ("shape.arrow", "shape_arrow"),
    ("shape.rectangle", "shape_rectangle"),
    ("shape.roundedRectangle", "shape_rounded_rectangle"),
    ("shape.ellipse", "shape_ellipse"),
    ("shape.triangle", "shape_triangle"),
    ("shape.diamond", "shape_diamond"),
    ("shape.star", "shape_star"),
    ("shape.heart", "shape_heart"),
    ("shape.straightConnector", "shape_straight_connector"),
    ("shape.straightArrowConnector", "shape_straight_arrow_connector"),
    ("shape.elbowConnector", "shape_elbow_connector"),
    ("shape.elbowArrowConnector", "shape_elbow_arrow_connector"),
    ("shape.curvedConnector", "shape_curved_connector"),
    ("shape.curvedArrowConnector", "shape_curved_arrow_connector"),
    ("alignCenter", "align_center"),
    ("blockAuthors", "block_authors"),
    ("deleteComment", "delete_comment"),
    ("deleteTable", "delete_table"),
    ("editRecipients", "edit_recipients"),
    ("export", "export"),
    ("options", "settings"),
    ("preview", "preview"),
    ("recover", "recover"),
    ("restrict", "restrict"),
    ("update", "update"),
    ("updateTable", "update_table"),
    ("alignLeft", "align_left"),
    ("alignRight", "align_right"),
    ("blankPage", "new"),
    ("bold", "bold"),
    ("bookmark", "bookmark"),
    ("bullets", "bullets"),
    ("chart", "chart"),
    ("check", "check"),
    ("clear", "clear_format"),
    ("close", "close"),
    ("closeOutline", "close"),
    ("columns", "columns"),
    ("comment", "comment"),
    ("sparkle", "sparkle"),
    ("copy", "copy"),
    ("cut", "cut"),
    ("find", "find"),
    ("fontMissing", "warning"),
    ("fontcolor", "font_color"),
    ("highlight", "highlight"),
    ("homeFolder", "home"),
    ("indent", "indent"),
    ("info", "info"),
    ("italic", "italic"),
    ("justify", "justify"),
    ("link", "link"),
    ("minus", "zoom_out"),
    ("newComment", "comment"),
    ("numbering", "numbering"),
    ("open", "open"),
    ("outdent", "outdent"),
    ("paste", "paste"),
    ("picture", "picture"),
    ("plus", "zoom_in"),
    ("print", "print"),
    ("redo", "redo"),
    ("save", "save"),
    ("search", "find"),
    // The arrow beside Undo, as SheetsWaraq draws it.
    ("undoList", "chevron"),
    ("shapes", "shape"),
    ("share", "share"),
    ("sort", "sort"),
    ("spelling", "spelling"),
    ("table", "table"),
    ("textBox", "textbox"),
    ("underline", "underline"),
    ("undo", "undo"),
    ("zoomIn", "zoom_in"),
    ("zoomOut", "zoom_out"),
];

/// The glyph the app's icon `name` is drawn with, when the shared set has it.
pub(super) fn find(name: &str) -> Option<&'static Shared> {
    // `writewaraq.save` is the app's own registry name of `save`.
    let name = name.strip_prefix("writewaraq.").unwrap_or(name);
    let id = MAP.iter().find(|(own, _)| *own == name)?.1;
    SHARED.iter().find(|s| s.id == id)
}

/// The pictures made so far: (id, pixels, dark, mirrored) -> texture.
type Made = HashMap<(&'static str, u32, bool, bool), TextureHandle>;

/// The SVG text at `size` logical points, rasterised to `px` pixels square.
fn raster(id: &str, size: u16, px: u32, dark: bool, mirrored: bool) -> Option<ColorImage> {
    let theme = if dark { waraq_icons::Theme::Dark } else { waraq_icons::Theme::Light };
    let text = waraq_icons::svg(id, size, theme, mirrored)?;
    let tree = resvg::usvg::Tree::from_str(&text, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(px, px)?;
    let scale = px as f32 / tree.size().width().max(1.0);
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Some(ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixmap.data()))
}

/// A shared drawing as a one-colour silhouette in the control's own ink: the File rail's Back arrow, white on the
/// brand colour as Word's is, where the set's blue drawing would vanish.
#[derive(waraq::ui::contract::MemoProps)]
pub(crate) struct Inked {
    id: &'static str,
}

/// The File rail's Back arrow.
pub(crate) static BACK: Inked = Inked { id: "chevron_left" };

/// `img` with every pixel white, its coverage kept as alpha: tinted by a colour, it paints in that colour alone.
fn silhouette(mut img: ColorImage) -> ColorImage {
    for p in &mut img.pixels {
        let a = p.a();
        *p = Color32::from_rgba_premultiplied(a, a, a, a);
    }
    img
}

/// The pictures that show a side of the page, not a reading direction: Align Left and Align Right put the text on
/// that side in a left-to-right and a right-to-left paragraph alike, so an Arabic window shows them as drawn.
const ON_THE_PAGE: [&str; 4] = ["align_left", "align_right", "align_start", "align_end"];

/// Whether `id` keeps its drawn side under right-to-left.
pub(crate) fn on_the_page(id: &str) -> bool {
    ON_THE_PAGE.contains(&id)
}

/// The mirroring `id` is painted with when the framework asks for `mirrored`.
pub(crate) fn painted_mirrored(id: &str, mirrored: bool) -> bool {
    mirrored && !on_the_page(id)
}

impl Glyph for Inked {
    fn directional(&self) -> bool {
        !on_the_page(self.id) && waraq_icons::info(self.id).is_some_and(|i| i.directional)
    }

    fn paint(&self, painter: &Painter, _tokens: &UiTokens, rect: Rect, color: Color32, mirrored: bool) {
        let mirrored = painted_mirrored(self.id, mirrored);
        let ctx = painter.ctx();
        let square = drawn_square(rect, ctx.pixels_per_point());
        let size = square.width().round().max(1.0) as u16;
        let px = (f32::from(size) * ctx.pixels_per_point()).round().max(1.0) as u32;
        let store = egui::Id::new("waraq-inked-icons");
        let key = (self.id, px, false, mirrored);
        let made = ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).get(&key).cloned());
        let texture = made.or_else(|| {
            let image = silhouette(raster(self.id, size, px, false, mirrored)?);
            let handle = ctx.load_texture(format!("inked-icon-{}-{px}-{mirrored}", self.id), image, TextureOptions::LINEAR);
            ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).insert(key, handle.clone()));
            Some(handle)
        });
        if let Some(texture) = texture {
            painter.image(texture.id(), square, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), color);
        }
    }
}

impl Shared {
    /// The texture for this icon at the rectangle's size, made once and kept in the context.
    fn texture(&self, ctx: &Context, rect: Rect, dark: bool, mirrored: bool) -> Option<TextureHandle> {
        let size = rect.width().min(rect.height()).round().max(1.0) as u16;
        let px = (f32::from(size) * ctx.pixels_per_point()).round().max(1.0) as u32;
        let key = (self.id, px, dark, mirrored);
        let store = egui::Id::new("waraq-shared-icons");
        let cached = ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).get(&key).cloned());
        if cached.is_some() {
            return cached;
        }
        let image = raster(self.id, size, px, dark, mirrored)?;
        let handle = ctx.load_texture(format!("shared-icon-{}-{px}-{dark}-{mirrored}", self.id), image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).insert(key, handle.clone()));
        Some(handle)
    }
}

/// A provider's mark in the assistants panel, from the set, beside the provider's name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn paint_mark(ui: &egui::Ui, rect: Rect, provider: waraq_ai::Provider, dark: bool) {
    let id = match provider {
        waraq_ai::Provider::Claude => "ai_claude",
        waraq_ai::Provider::ChatGpt => "ai_chatgpt",
        waraq_ai::Provider::Gemini => "ai_gemini",
    };
    let square = drawn_square(rect, ui.ctx().pixels_per_point());
    if let Some(texture) = SHARED.iter().find(|s| s.id == id).and_then(|s| s.texture(ui.ctx(), square, dark, false)) {
        ui.painter().image(texture.id(), square, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// A large picture of the set (a gallery tile's, 48 points or more, such as `chart_type_*`): drawn at the side of the
/// largest square that fits `rect`, centred, in the light or dark drawing.
pub(crate) fn paint_picture(painter: &Painter, id: &'static str, rect: Rect, dark: bool) {
    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();
    let side = rect.width().min(rect.height()).floor().max(1.0);
    let min = (rect.center() - egui::vec2(side, side) / 2.0) * ppp;
    let square = Rect::from_min_size(egui::pos2(min.x.round(), min.y.round()) / ppp, egui::vec2(side, side));
    if let Some(texture) = (Shared { id }).texture(ctx, square, dark, false) {
        painter.image(texture.id(), square, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// The sides the set is drawn at; a slot a little larger shows the drawing at its own side, not stretched.
const DRAWN: [f32; 4] = [32.0, 24.0, 20.0, 16.0];

/// The square an icon is painted in: the largest drawn side that fits `rect` and is at most 4 points smaller
/// (a 36-point ribbon slot shows the 32-point drawing, a 17-point one the 16), else `rect`'s own side; centred
/// in `rect` and placed on whole pixels, so the drawing's lines land on the screen's pixels.
fn drawn_square(rect: Rect, ppp: f32) -> Rect {
    let side = rect.width().min(rect.height());
    let side = DRAWN.into_iter().find(|d| *d <= side && side - d <= 4.0).unwrap_or(side);
    let min = (rect.center() - egui::vec2(side, side) / 2.0) * ppp;
    Rect::from_min_size(egui::pos2(min.x.round(), min.y.round()) / ppp, egui::vec2(side, side))
}

impl Glyph for Shared {
    fn directional(&self) -> bool {
        !on_the_page(self.id) && waraq_icons::info(self.id).is_some_and(|i| i.directional)
    }

    /// `mirrored` is the framework's "this directional glyph is painted under right-to-left"; the set mirrors
    /// itself from it, so the icon is not flipped a second time.
    fn paint(&self, painter: &Painter, tokens: &UiTokens, rect: Rect, color: Color32, mirrored: bool) {
        let mirrored = painted_mirrored(self.id, mirrored);
        let ctx = painter.ctx();
        // The interface's own mode, from its background: egui's dark flag follows the system's setting, which can
        // differ, and the dark drawings are pale on a light ribbon.
        let bg = rgba_color(tokens.color.surface.background);
        let dark = u32::from(bg.r()) + u32::from(bg.g()) + u32::from(bg.b()) < 3 * 128;
        let square = drawn_square(rect, ctx.pixels_per_point());
        // A disabled button passes `text.disabled` as `color`; a picture can only show that by fading.
        let tint = if color == rgba_color(tokens.color.text.disabled) { Color32::from_white_alpha(102) } else { Color32::WHITE };
        if let Some(texture) = self.texture(ctx, square, dark, mirrored) {
            painter.image(texture.id(), square, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The inked Back arrow keeps the drawing's shape and takes the ink alone: no pixel has any colour but white.
    #[test]
    fn a_silhouette_is_white_with_the_drawing_coverage() {
        let image = raster(BACK.id, 16, 32, false, false).expect("the arrow draws");
        let covered = image.pixels.iter().filter(|p| p.a() > 0).count();
        let white = silhouette(image);
        assert!(covered > 0 && white.pixels.iter().filter(|p| p.a() > 0).count() == covered);
        assert!(white.pixels.iter().all(|p| p.r() == p.a() && p.g() == p.a() && p.b() == p.a()));
    }

    /// A slot a little larger than a drawn side shows the drawing at that side, centred on whole pixels.
    #[test]
    fn slots_show_the_drawing_at_its_own_side() {
        let slot = |x: f32, side: f32| Rect::from_min_size(egui::pos2(x, 10.0), egui::vec2(side, side));
        let near = |a: egui::Vec2, b: egui::Vec2| (a - b).length() < 1e-3;
        let square = drawn_square(slot(20.0, 36.0), 1.0);
        assert!(near(square.size(), egui::vec2(32.0, 32.0)), "{square:?}");
        assert!(near(square.min.to_vec2(), egui::vec2(22.0, 12.0)), "{square:?}");
        assert!(near(drawn_square(slot(20.3, 17.0), 1.5).size(), egui::vec2(16.0, 16.0)));
        let min = drawn_square(slot(20.3, 17.0), 1.5).min * 1.5;
        assert!((min.x - min.x.round()).abs() < 1e-3 && (min.y - min.y.round()).abs() < 1e-3, "{min:?} is off the pixels");
        assert!(near(drawn_square(slot(0.0, 48.0), 1.0).size(), egui::vec2(48.0, 48.0)));
        assert!(near(drawn_square(slot(0.0, 12.0), 1.0).size(), egui::vec2(12.0, 12.0)));
    }

    /// How many icons named in the source the shared set still lacks.
    const LEGACY_LIMIT: usize = 0;

    /// Every mapped command has a shared glyph, and every shared id exists in the set.
    #[test]
    fn every_mapped_id_resolves_in_the_set() {
        for (own, id) in MAP {
            assert!(find(own).is_some(), "{own} has no glyph");
            assert!(waraq_icons::info(id).is_some(), "{id} is not in waraq-icons");
        }
    }

    /// Buttons get their icons from [`super::spec`] (or `for_command`), which look here first. `IconId::new` and
    /// `icons::id` draw the app's old SVG even when the set has the icon, so no button may use them.
    #[test]
    fn no_button_bypasses_the_shared_set() {
        fn scan(dir: &std::path::Path, bad: &mut Vec<String>, legacy: &mut std::collections::BTreeSet<String>) {
            for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
                if path.is_dir() {
                    if name != "icons" {
                        scan(&path, bad, legacy);
                    }
                } else if name.ends_with(".rs") && name != "icons.rs" && name != "tests.rs" {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    if text.contains(concat!("IconId::new", "(")) || text.contains(concat!(".icon(crate::icons::id", "(")) {
                        bad.push(path.display().to_string());
                    }
                    for part in text.split("icons::spec(\"").skip(1) {
                        let icon = part.split('"').next().unwrap_or_default();
                        if find(icon).is_none() {
                            legacy.insert(icon.to_owned());
                        }
                    }
                }
            }
        }
        let (mut bad, mut legacy) = (Vec::new(), std::collections::BTreeSet::new());
        scan(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bad, &mut legacy);
        assert!(bad.is_empty(), "these files draw old SVG icons directly, use icons::spec: {bad:?}");
        println!("legacy icons still used by name: {} {legacy:?}", legacy.len());
        // Only goes down, as the shared set gains icons.
        assert!(legacy.len() <= LEGACY_LIMIT, "{} legacy icons, limit {LEGACY_LIMIT}: {legacy:?}", legacy.len());
    }

    /// Align Left and Align Right: the lit button's picture shows the side of the page the text goes to, in a
    /// left-to-right and a right-to-left paragraph, in the English and the Arabic interface (the ribbon and the
    /// right-click toolbar paint the same glyph).
    #[test]
    fn align_pictures_show_the_side_the_text_goes_to() {
        use serde_json::json;
        use writewaraq_doc::Align;
        // The picture's ink sits left of the middle.
        let ink_left = |id: &str, framework_mirrors: bool| {
            let img = raster(id, 20, 20, false, painted_mirrored(id, framework_mirrors)).expect("the picture draws");
            let [w, _] = img.size;
            let (mut sum, mut weight) = (0.0_f32, 0.0_f32);
            for (i, p) in img.pixels.iter().enumerate() {
                let a = f32::from(p.a());
                sum += a * (i % w) as f32;
                weight += a;
            }
            sum / weight.max(1.0) < w as f32 / 2.0
        };
        for (command, icon, left) in [("para.alignLeft", "alignLeft", true), ("para.alignRight", "alignRight", false)] {
            let id = MAP.iter().find(|(name, _)| *name == icon).map(|(_, id)| *id).expect("the button has a shared picture");
            for arabic in [false, true] {
                // The framework mirrors a directional glyph in a right-to-left window.
                let framework_mirrors = arabic && Shared { id }.directional();
                assert_eq!(ink_left(id, framework_mirrors), left, "{icon}'s picture in the {} interface", if arabic { "Arabic" } else { "English" });
                for rtl in [false, true] {
                    let mut s = writewaraq_engine::Session::new(writewaraq_doc::Document::new());
                    s.run("text.insert", &json!({"text": "abc"})).expect("typed");
                    if rtl {
                        s.run("para.rtl", &json!({})).expect("right-to-left");
                    }
                    s.run(command, &json!({})).expect("aligned");
                    let para = s.doc.para_at(&s.sel.focus).expect("the paragraph");
                    let resolved = s.doc.styles.resolve_para(&para.props);
                    let on_page = resolved.align.visual(resolved.bidi);
                    assert_eq!(resolved.bidi, rtl);
                    assert_eq!(on_page == Align::Left, left, "{command} in a {} paragraph puts the text on the side its picture shows", if rtl { "right-to-left" } else { "left-to-right" });
                }
            }
        }
    }

    /// The set draws in both themes, and the directional icons differ under right-to-left.
    #[test]
    fn light_dark_and_right_to_left_are_drawn() {
        for s in SHARED {
            let light = raster(s.id, 20, 20, false, false).expect("light");
            let dark = raster(s.id, 20, 20, true, false).expect("dark");
            assert!(light.pixels.iter().any(|p| p.a() > 0), "{} is empty", s.id);
            assert_ne!(light.pixels, dark.pixels, "{} is the same in both themes", s.id);
        }
        let ltr = raster("align_start", 20, 20, false, false).expect("ltr");
        let rtl = raster("align_start", 20, 20, false, true).expect("rtl");
        assert_ne!(ltr.pixels, rtl.pixels, "align_start does not mirror");
        assert!(Shared { id: "undo" }.directional() && !Shared { id: "save" }.directional());
    }
}
