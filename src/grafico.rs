use crate::nucleo::{demo_cases, guide, Case};

/// Priority bars per sanitation case, deterministic byte-for-byte.
pub fn chart_svg(cases: &[Case]) -> String {
    let s = guide(cases).expect("demo cases are valid");
    let colors = |lvl: &str| match lvl {
        "critical" => "#ef4444",
        "high" => "#f59e0b",
        "moderate" => "#4da3ff",
        _ => "#22c55e",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 460\" role=\"img\" aria-label=\"Sanitation case priority\">\n");
    out.push_str("<rect width=\"920\" height=\"460\" fill=\"#04101f\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#eaf4ff\">ARA 1091 - Sanitation priority by case (0-10)</text>\n");
    for (i, g) in s.ranking.iter().enumerate() {
        let y = 86 + i * 64;
        let w = g.priority / 10.0 * 440.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#bcd9ff\">{}</text>",
            y + 22, g.name
        ));
        out.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(g.level)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {} {}</text>\n",
            342.0 + w, y + 22, g.priority, g.level, g.escalation
        ));
    }
    out.push_str("</svg>\n");
    out
}

pub fn demo_chart() -> String {
    chart_svg(&demo_cases())
}
