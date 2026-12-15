//! Gráfico SVG do cardápio da demo — gerado pelo próprio agente,
//! determinístico byte a byte.

use crate::nucleo::{buscar, cardapio_demo, custo, receitas_demo};

pub fn grafico_svg() -> String {
    let receitas = receitas_demo();
    let itens: Vec<(String, f64, f64)> = cardapio_demo()
        .iter()
        .map(|(nome, porcoes)| {
            let r = buscar(&receitas, nome).expect("receita da demo existe");
            (format!("{} ({} porções)", r.nome, porcoes), custo(r, *porcoes), *porcoes)
        })
        .collect();
    let total: f64 = itens.iter().map(|(_, c, _)| c).sum();
    let maximo = itens.iter().map(|(_, c, _)| *c).fold(0.0_f64, f64::max).max(1.0);
    let cores = ["#b5651d", "#7a4a21", "#588157"];
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"300\" viewBox=\"0 0 720 300\">\n");
    s.push_str("<rect width=\"720\" height=\"300\" fill=\"#fdf6e3\"/>\n");
    s.push_str("<text x=\"36\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"22\" fill=\"#5b3a1e\">Custo do cardápio de exemplo</text>\n");
    s.push_str(&format!(
        "<text x=\"36\" y=\"66\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#555\">total estimado R$ {total:.2} pelos preços digitados nas receitas</text>\n"
    ));
    let mut y = 96;
    for (i, (nome, valor, _)) in itens.iter().enumerate() {
        let largura = (360.0 * valor / maximo) as i64;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#222\">{nome}</text>\n",
            y + 16
        ));
        s.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"{largura}\" height=\"22\" rx=\"3\" fill=\"{}\"/>\n",
            cores[i % cores.len()]
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#222\">R$ {valor:.2}</text>\n",
            308 + largura,
            y + 16
        ));
        y += 52;
    }
    s.push_str("<text x=\"36\" y=\"280\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#777\">ARA 528 Culinária — preços seus, sem cotação ao vivo.</text>\n");
    s.push_str("</svg>\n");
    s
}
