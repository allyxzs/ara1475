use crate::json::escape;
use crate::nucleo::{explore, Cluster};

/// Escape-velocity bars per cluster (largest first), deterministic byte-for-byte.
pub fn chart_svg(clusters: &[Cluster]) -> String {
    let s = explore(clusters, "escape", 0.0, 0.0).expect("catalog is valid");
    let max = s.ranking.iter().map(|e| e.escape_kms).fold(0.0_f64, f64::max);
    let height = 110 + s.ranking.len() * 34;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Escape velocity by globular cluster\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#0a0803\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#fef3c7\">ARA 1475 — Escape velocity estimate (km/s)</text>\n",
        height
    ));
    out.push_str("<text x=\"40\" y=\"72\" font-family=\"monospace\" font-size=\"14\" fill=\"#d6c48f\">sqrt(2 G M / r_h) from approximate catalog values</text>\n");
    for (i, e) in s.ranking.iter().enumerate() {
        let y = 92 + i * 34;
        let w = e.escape_kms / max * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#fde68a\">{}</text>",
            y + 17, escape(&e.cluster.name)
        ));
        out.push_str(&format!(
            "<rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"7\" fill=\"#fcd34d\"/>",
            y, w
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.1} km/s</text>\n",
            242.0 + w, y + 17, e.escape_kms
        ));
    }
    out.push_str("</svg>\n");
    out
}
