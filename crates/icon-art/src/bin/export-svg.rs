//! Renders every GridCraft icon to an SVG (16×16 viewBox) under the output dir
//! (arg 1, default `svg-out/`), so a web UI can use the exact same artwork.
//! Colours are GridCraft's light-theme palette, baked in.

use std::fmt::Write as _;
use gridcraft_icon_art::{draw, Canvas, FnGlyph, Icon, Palette, Rgba};

pub const ICONS: &[(Icon, &str)] = &[
    (Icon::Paste, "paste"),
    (Icon::Cut, "cut"),
    (Icon::Copy, "copy"),
    (Icon::Brush, "brush"),
    (Icon::Bold, "bold"),
    (Icon::Italic, "italic"),
    (Icon::Underline, "underline"),
    (Icon::Strike, "strike"),
    (Icon::Borders, "borders"),
    (Icon::BorderAll, "borderAll"),
    (Icon::BorderNone, "borderNone"),
    (Icon::BorderOutside, "borderOutside"),
    (Icon::BorderThick, "borderThick"),
    (Icon::Fill, "fill"),
    (Icon::FontColor, "fontColor"),
    (Icon::AlignTop, "alignTop"),
    (Icon::AlignMiddle, "alignMiddle"),
    (Icon::AlignBottom, "alignBottom"),
    (Icon::AlignLeft, "alignLeft"),
    (Icon::AlignCenter, "alignCenter"),
    (Icon::AlignRight, "alignRight"),
    (Icon::Orientation, "orientation"),
    (Icon::IndentDec, "indentDec"),
    (Icon::IndentInc, "indentInc"),
    (Icon::Wrap, "wrap"),
    (Icon::Merge, "merge"),
    (Icon::Currency, "currency"),
    (Icon::Percent, "percent"),
    (Icon::Comma, "comma"),
    (Icon::DecInc, "decInc"),
    (Icon::DecDec, "decDec"),
    (Icon::CondFormat, "condFormat"),
    (Icon::FormatTable, "formatTable"),
    (Icon::CellStyles, "cellStyles"),
    (Icon::Insert, "insert"),
    (Icon::Delete, "delete"),
    (Icon::Format, "format"),
    (Icon::Sum, "sum"),
    (Icon::FillDown, "fillDown"),
    (Icon::Eraser, "eraser"),
    (Icon::SortFilter, "sortFilter"),
    (Icon::Find, "find"),
    (Icon::Undo, "undo"),
    (Icon::Redo, "redo"),
    (Icon::Save, "save"),
    (Icon::Home, "home"),
    (Icon::More, "more"),
    (Icon::Chevron, "chevron"),
    (Icon::ChevronUp, "chevronUp"),
    (Icon::Close, "close"),
    (Icon::Check, "check"),
    (Icon::Fx, "fx"),
    (Icon::Plus, "plus"),
    (Icon::Left, "left"),
    (Icon::Right, "right"),
    (Icon::Normal, "normal"),
    (Icon::PageLayout, "pageLayout"),
    (Icon::PageBreak, "pageBreak"),
    (Icon::Minus, "minus"),
    (Icon::Table, "table"),
    (Icon::PivotTable, "pivotTable"),
    (Icon::Chart, "chart"),
    (Icon::ChartBar, "chartBar"),
    (Icon::ChartLine, "chartLine"),
    (Icon::ChartPie, "chartPie"),
    (Icon::ChartScatter, "chartScatter"),
    (Icon::Picture, "picture"),
    (Icon::Shapes, "shapes"),
    (Icon::Link, "link"),
    (Icon::Comment, "comment"),
    (Icon::Note, "note"),
    (Icon::TextBox, "textBox"),
    (Icon::WordArt, "wordArt"),
    (Icon::Symbol, "symbol"),
    (Icon::Equation, "equation"),
    (Icon::Sparkline, "sparkline"),
    (Icon::Checkbox, "checkbox"),
    (Icon::Button, "button"),
    (Icon::Slider, "slider"),
    (Icon::Spin, "spin"),
    (Icon::Function, "function"),
    (Icon::Name, "name"),
    (Icon::Trace, "trace"),
    (Icon::Calc, "calc"),
    (Icon::Filter, "filter"),
    (Icon::SortAsc, "sortAsc"),
    (Icon::SortDesc, "sortDesc"),
    (Icon::Duplicates, "duplicates"),
    (Icon::TextColumns, "textColumns"),
    (Icon::Validation, "validation"),
    (Icon::Group, "group"),
    (Icon::Ungroup, "ungroup"),
    (Icon::Subtotal, "subtotal"),
    (Icon::Lock, "lock"),
    (Icon::Spell, "spell"),
    (Icon::Freeze, "freeze"),
    (Icon::Zoom, "zoom"),
    (Icon::Gridlines, "gridlines"),
    (Icon::Theme, "theme"),
    (Icon::Margins, "margins"),
    (Icon::Orient, "orient"),
    (Icon::SheetRtl, "sheetRtl"),
    (Icon::Paper, "paper"),
    (Icon::PrintArea, "printArea"),
    (Icon::Script, "script"),
    (Icon::Pen, "pen"),
    (Icon::Share, "share"),
    (Icon::Search, "search"),
    (Icon::Settings, "settings"),
    (Icon::Appearance, "appearance"),
    (Icon::Sheet, "sheet"),
    (Icon::SheetList, "sheetList"),
    (Icon::Book, "book"),
    (Icon::Folder, "folder"),
    (Icon::FnBook(FnGlyph::Star), "fnStar"),
    (Icon::FnBook(FnGlyph::Coins), "fnCoins"),
    (Icon::FnBook(FnGlyph::Question), "fnQuestion"),
    (Icon::FnBook(FnGlyph::Letter), "fnLetter"),
    (Icon::FnBook(FnGlyph::Clock), "fnClock"),
    (Icon::FnBook(FnGlyph::Magnifier), "fnMagnifier"),
    (Icon::FnBook(FnGlyph::Theta), "fnTheta"),
    (Icon::FnBook(FnGlyph::Dots), "fnDots"),
    (Icon::Header, "header"),
    (Icon::Footer, "footer"),
    (Icon::PageNumber, "pageNumber"),
    (Icon::PageCount, "pageCount"),
    (Icon::Calendar, "calendar"),
    (Icon::Clock, "clock"),
    (Icon::FileName, "fileName"),
    (Icon::Back, "back"),
    (Icon::NewFile, "newFile"),
    (Icon::OpenFolder, "openFolder"),
    (Icon::Info, "info"),
    (Icon::Print, "print"),
    (Icon::QuickAnalysis, "quickAnalysis"),
    (Icon::Macro, "macro"),
    (Icon::Record, "record"),
    (Icon::Relative, "relative"),
    (Icon::Collapse, "collapse"),
    (Icon::Expand, "expand"),
    (Icon::Play, "play"),
    (Icon::Step, "step"),
    (Icon::Continue, "continue"),
    (Icon::RunTo, "runTo"),
    (Icon::StopSquare, "stopSquare"),
];
/// A `Canvas` that writes SVG elements into a string (16×16 user space).
struct Svg {
    body: String,
}

fn hex(c: Rgba) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}
fn opacity(c: Rgba) -> String {
    if c.a == 255 { String::new() } else { format!(" opacity=\"{:.3}\"", c.a as f32 / 255.0) }
}
fn pts(p: &[(f32, f32)]) -> String {
    p.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(" ")
}

impl Canvas for Svg {
    fn line(&mut self, p: &[(f32, f32)], c: Rgba, w: f32) {
        let _ = write!(self.body,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\"{} stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            pts(p), hex(c), opacity(c), w);
    }
    fn closed(&mut self, p: &[(f32, f32)], c: Rgba, w: f32) {
        let _ = write!(self.body,
            "<polygon points=\"{}\" fill=\"none\" stroke=\"{}\"{} stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
            pts(p), hex(c), opacity(c), w);
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, fill: Option<Rgba>, stroke: Option<Rgba>) {
        self.rect_round(x, y, w, h, fill, stroke, 1.0);
    }
    fn rect_round(&mut self, x: f32, y: f32, w: f32, h: f32, fill: Option<Rgba>, stroke: Option<Rgba>, r: f32) {
        let f = fill.map(|c| format!(" fill=\"{}\"{}", hex(c), opacity(c))).unwrap_or_else(|| " fill=\"none\"".into());
        let s = stroke.map(|c| format!(" stroke=\"{}\"{} stroke-width=\"1\"", hex(c), opacity(c))).unwrap_or_default();
        let _ = write!(self.body, "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"{r}\"{f}{s}/>");
    }
    fn poly(&mut self, p: &[(f32, f32)], fill: Rgba) {
        let _ = write!(self.body, "<polygon points=\"{}\" fill=\"{}\"{}/>", pts(p), hex(fill), opacity(fill));
    }
    fn circle(&mut self, x: f32, y: f32, r: f32, fill: Option<Rgba>, stroke: Option<Rgba>) {
        let f = fill.map(|c| format!(" fill=\"{}\"{}", hex(c), opacity(c))).unwrap_or_else(|| " fill=\"none\"".into());
        let s = stroke.map(|c| format!(" stroke=\"{}\"{} stroke-width=\"1\"", hex(c), opacity(c))).unwrap_or_default();
        let _ = write!(self.body, "<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\"{f}{s}/>");
    }
    fn bezier(&mut self, p: [(f32, f32); 4], c: Rgba, w: f32) {
        let _ = write!(self.body,
            "<path d=\"M {},{} C {},{} {},{} {},{}\" fill=\"none\" stroke=\"{}\"{} stroke-width=\"{}\" stroke-linecap=\"round\"/>",
            p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1, p[3].0, p[3].1, hex(c), opacity(c), w);
    }
    fn text(&mut self, x: f32, y: f32, t: &str, size: f32, c: Rgba, style: (bool, bool)) {
        let weight = if style.0 { " font-weight=\"700\"" } else { "" };
        let italic = if style.1 { " font-style=\"italic\"" } else { "" };
        let _ = write!(self.body,
            "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" font-family=\"-apple-system, Segoe UI, Roboto, sans-serif\" text-anchor=\"middle\" dominant-baseline=\"central\" fill=\"{}\"{weight}{italic}>{}</text>",
            hex(c), xml_escape(t));
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "svg-out".into());
    std::fs::create_dir_all(&out).unwrap();
    // GridCraft draws ribbon icons in the light theme's dim text colour.
    let ink = Rgba::rgb(0x616161);
    let pal = Palette::light();
    for (icon, name) in ICONS {
        let mut canvas = Svg { body: String::new() };
        draw(&mut canvas, *icon, ink, &pal);
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\">{}</svg>\n",
            canvas.body
        );
        std::fs::write(format!("{out}/{name}.svg"), svg).unwrap();
    }
    println!("wrote {} icons to {out}/", ICONS.len());
}
