use ara528::grafico::grafico_svg;
use ara528::nucleo::{
    analisar_texto, arredondar, buscar, cardapio_demo, converter, custo, despensa_demo, escalar,
    formatar_base, lista_compras, receitas_demo, Familia,
};
use ara528::servidor::{demo_json, receita_json};

#[test]
fn demo_cardapio_valores() {
    let receitas = receitas_demo();
    assert_eq!(receitas.len(), 3);
    let bolo = buscar(&receitas, "bolo").unwrap();
    assert_eq!(arredondar(custo(bolo, 8.0)), 10.12);
    assert_eq!(arredondar(custo(bolo, 12.0)), 15.18);
    let total: f64 = cardapio_demo()
        .iter()
        .map(|(nome, p)| custo(buscar(&receitas, nome).unwrap(), *p))
        .sum();
    assert_eq!(arredondar(total), 42.73);
}

#[test]
fn escalar_bolo_12_porcoes() {
    let receitas = receitas_demo();
    let bolo = buscar(&receitas, "fubá").unwrap();
    let ings = escalar(bolo, 12.0);
    assert_eq!(ings[0].quantidade, 450.0); // fubá
    assert_eq!(ings[2].quantidade, 4.5); // ovos
    assert_eq!(ings[3].quantidade, 360.0); // leite
}

#[test]
fn conversoes_de_cozinha() {
    assert_eq!(converter(2.0, "xicara", "ml").unwrap(), 480.0);
    assert_eq!(converter(1.0, "colher_sopa", "colher_cha").unwrap(), 3.0);
    assert_eq!(converter(1.5, "kg", "g").unwrap(), 1500.0);
    assert!(converter(1.0, "g", "ml").is_err());
    assert!(converter(1.0, "pitada", "g").is_err());
}

#[test]
fn formatar_base_legivel() {
    assert_eq!(formatar_base(Familia::Massa, 1500.0), "1,5 kg");
    assert_eq!(formatar_base(Familia::Massa, 450.0), "450 g");
    assert_eq!(formatar_base(Familia::Volume, 1440.0), "1,44 l");
    assert_eq!(formatar_base(Familia::Unidade, 4.5), "4,5 un");
}

#[test]
fn lista_compras_agrega_e_desconta_despensa() {
    let receitas = receitas_demo();
    let cardapio: Vec<(&ara528::nucleo::Receita, f64)> = cardapio_demo()
        .iter()
        .map(|(nome, p)| (buscar(&receitas, nome).unwrap(), *p))
        .collect();
    let compras = lista_compras(&cardapio, &despensa_demo()).unwrap();
    let acha = |nome: &str| compras.iter().find(|i| i.nome == nome);
    assert_eq!(acha("azeite").unwrap().base, 55.0); // 60+45 da despensa de 50
    assert_eq!(acha("açúcar").unwrap().base, 100.0); // 300 − 200 da despensa
    assert_eq!(acha("cebola").unwrap().base, 3.0); // arroz ×2 + salada
    assert!(acha("sal").is_none()); // despensa cobre tudo
    assert!(acha("água").is_none()); // torneira, não feira
    let total: f64 = compras.iter().map(|i| i.custo).sum();
    assert_eq!(arredondar(total), 39.43);
}

#[test]
fn parser_rejeita_lixo() {
    assert!(analisar_texto("").is_err());
    assert!(analisar_texto("receita: X\ningrediente: 1 pitada sal\n").is_err());
    assert!(analisar_texto("porcoes: 2\n").is_err());
    let ok = analisar_texto("receita: Chá\nporcoes: 1\ningrediente: 250 ml água\npasso: Ferva.\n").unwrap();
    assert_eq!(ok[0].ingredientes.len(), 1);
}

#[test]
fn grafico_deterministico_e_igual_ao_asset() {
    let g = grafico_svg();
    assert_eq!(g, grafico_svg());
    assert!(g.contains("R$ 42.73") || g.contains("42.73"));
    let asset = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"))
        .expect("assets/grafico.svg existe");
    assert_eq!(asset, g);
}

#[test]
fn json_da_api() {
    let demo = demo_json();
    assert!(demo.contains("\"total_cardapio\":42.73"), "{demo}");
    assert!(demo.contains("\"total_compras\":39.43"), "{demo}");
    let bolo = receita_json("bolo", 12.0).unwrap();
    assert!(bolo.contains("\"custo\":15.18"), "{bolo}");
    assert!(bolo.contains("450 g"), "{bolo}");
    assert!(receita_json("sushi", 2.0).is_none());
}
