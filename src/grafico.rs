use crate::nucleo::Summary;
fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }
pub fn grafico(s: &Summary) -> String {
    let max = s.bars.iter().map(|(_, v)| *v).fold(1.0_f64, f64::max);
    let h = 90 + s.bars.len() * 44;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\">\n<rect width=\"760\" height=\"{h}\" rx=\"24\" fill=\"#12081f\"/>\n<text x=\"32\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#f3eaff\">ARA 1179 — Neurodiversity Plan</text>\n");
    for (i, (label, v)) in s.bars.iter().enumerate() {
        let y = 76 + i * 44;
        let w = (420.0 * v / max).round() as i64;
        out += &format!("<text x=\"32\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#f3eaff\">{}</text>\n<rect x=\"300\" y=\"{}\" width=\"{w}\" height=\"22\" rx=\"11\" fill=\"#c084fc\"/>\n<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#f3eaff\">{:.0}</text>\n",
            y + 17, xml(&label.chars().take(30).collect::<String>()), y, 312 + w, y + 17, v);
    }
    out + "</svg>\n"
}
