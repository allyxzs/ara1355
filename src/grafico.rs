//! Deterministic SVG chart of the demo curation scores.

use crate::nucleo::Curation;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn grafico_svg(curation: &Curation) -> String {
    let n = curation.selected.len();
    let height = 96 + n * 54;
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 {height}\" font-family=\"sans-serif\">\n"));
    svg.push_str("<rect width=\"900\" height=\"100%\" fill=\"#221310\"/>\n");
    svg.push_str("<text x=\"40\" y=\"48\" font-size=\"26\" font-weight=\"bold\" fill=\"#f7f2ea\">ARA 1355 — Craft Curator · curation scores</text>\n");
    for (i, s) in curation.selected.iter().enumerate() {
        let y = 76 + i * 54;
        let w = (s.score / 100.0 * 460.0).round() as i64;
        let color = if i % 2 == 0 { "#e2725b" } else { "#f2b880" };
        svg.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"16\" fill=\"#e8dccb\">{}</text>\n",
            y + 20, xml_escape(&s.piece.name)));
        svg.push_str(&format!(
            "<rect x=\"340\" y=\"{y}\" width=\"{w}\" height=\"26\" rx=\"8\" fill=\"{color}\"/>\n"));
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"16\" font-weight=\"bold\" fill=\"#f7f2ea\">{:.1}</text>\n",
            352 + w, y + 20, s.score));
    }
    svg.push_str("</svg>\n");
    svg
}
