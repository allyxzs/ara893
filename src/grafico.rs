//! Gráfico determinístico do ARA 893: resíduo por material (20 unidades).

use crate::nucleo::MATERIAIS;

pub fn grafico_svg() -> String {
    let unidades = 20.0;
    let valores: Vec<f64> = MATERIAIS.iter()
        .map(|m| m.residuo_g_unidade * unidades).collect();
    let maxv = valores.iter().cloned().fold(1.0f64, f64::max);
    let (w, h, base) = (920, 480, 390.0);
    let passo = 800.0 / MATERIAIS.len() as f64;
    let cores = ["#f2c14e", "#7fb069", "#d94f30", "#4e8098", "#8e6cc8", "#26241f"];
    let mut barras = String::new();
    for (i, m) in MATERIAIS.iter().enumerate() {
        let v = valores[i];
        let alt = (290.0 * v / maxv).max(3.0);
        let x = 60.0 + i as f64 * passo;
        let nome_curto = m.nome.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
        barras.push_str(&format!(
            "<rect x=\"{x:.0}\" y=\"{:.0}\" width=\"{:.0}\" height=\"{alt:.0}\" rx=\"4\" \
             fill=\"{}\" stroke=\"#26241f\" stroke-width=\"2\"/>\
             <text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"19\" \
             text-anchor=\"middle\" fill=\"#26241f\">{v:.0}g</text>\
             <text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"13\" \
             text-anchor=\"middle\" fill=\"#26241f\">{nome_curto}</text>\
             <text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"12\" \
             text-anchor=\"middle\" fill=\"#55503f\">some em {}d</text>",
            base - alt, passo - 20.0, cores[i % cores.len()],
            x + (passo - 20.0) / 2.0, base - alt - 10.0,
            x + (passo - 20.0) / 2.0, base + 24.0,
            x + (passo - 20.0) / 2.0, base + 44.0, m.dias_para_sumir));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#efe9dc\"/>\
         <text x=\"40\" y=\"50\" font-family=\"Arial\" font-size=\"26\" font-weight=\"bold\" \
         fill=\"#26241f\">ARA 893 · resíduo por material (20 unidades)</text>\
         <line x1=\"50\" y1=\"{base}\" x2=\"880\" y2=\"{base}\" stroke=\"#26241f\" stroke-width=\"3\"/>\
         {barras}\
         <text x=\"40\" y=\"462\" font-family=\"monospace\" font-size=\"15\" fill=\"#55503f\">\
         material efêmero = arte que some sem deixar rastro · gerado pelo próprio código</text></svg>\n")
}
