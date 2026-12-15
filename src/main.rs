//! CLI do ARA 528 — Culinária.

use ara528::grafico::grafico_svg;
use ara528::nucleo::{
    arredondar, buscar, cardapio_demo, converter, custo, despensa_demo, em_base, escalar,
    formatar_base, lista_compras, receitas_demo,
};
use ara528::{servidor, PORTA, VERSAO};

fn ajuda() {
    println!(
        "ARA 528 — Culinária {VERSAO} (local e privado)\n\n\
         Uso: ara528 <comando>\n\
         \x20 demo                          demonstração offline (cardápio + compras)\n\
         \x20 receitas                      lista as receitas de exemplo\n\
         \x20 receita <nome> [--porcoes N]  receita escalada com custo\n\
         \x20 compras                       lista de compras do cardápio da demo\n\
         \x20 converter <qtd> <de> <para>   ex.: converter 2 xicara ml\n\
         \x20 grafico [arquivo]             gera o gráfico SVG (padrão assets/grafico.svg)\n\
         \x20 serve [--porta N]             interface web em 127.0.0.1:{PORTA}\n\
         \x20 --version | --help"
    );
}

fn mostrar_compras() {
    let receitas = receitas_demo();
    let cardapio: Vec<(&ara528::nucleo::Receita, f64)> = cardapio_demo()
        .iter()
        .map(|(nome, p)| (buscar(&receitas, nome).expect("demo"), *p))
        .collect();
    let compras = lista_compras(&cardapio, &despensa_demo()).expect("demo");
    println!("Lista de compras (despensa já descontada):");
    let mut total = 0.0;
    for item in &compras {
        total += item.custo;
        println!(
            "  {:<24} {:>10}  R$ {:>6.2}",
            item.nome,
            formatar_base(item.familia, item.base),
            arredondar(item.custo)
        );
    }
    println!("  {:<24} {:>10}  R$ {:>6.2}", "Total da feira", "", arredondar(total));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    match comando {
        "--version" | "-V" => println!("ara528 {VERSAO}"),
        "--help" | "-h" | "" => ajuda(),
        "demo" => {
            let receitas = receitas_demo();
            println!("Cardápio de exemplo (preços digitados nas receitas):");
            let mut total = 0.0;
            for (nome, porcoes) in cardapio_demo() {
                let r = buscar(&receitas, nome).expect("demo");
                let c = custo(r, porcoes);
                total += c;
                println!(
                    "  {:<26} {:>4.0} porções · {} min · R$ {:.2}",
                    r.nome,
                    porcoes,
                    r.tempo_min,
                    arredondar(c)
                );
            }
            println!("  Total do cardápio: R$ {:.2}", arredondar(total));
            mostrar_compras();
        }
        "receitas" => {
            for r in receitas_demo() {
                println!(
                    "{} — {:.0} porções, {} min, R$ {:.2}",
                    r.nome,
                    r.porcoes,
                    r.tempo_min,
                    arredondar(custo(&r, r.porcoes))
                );
            }
        }
        "receita" => {
            let nome = args.get(1).cloned().unwrap_or_default();
            let mut porcoes: Option<f64> = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--porcoes" {
                    porcoes = args.get(i + 1).and_then(|v| v.parse().ok());
                    i += 1;
                }
                i += 1;
            }
            let receitas = receitas_demo();
            match buscar(&receitas, &nome) {
                Some(r) => {
                    let p = porcoes.unwrap_or(r.porcoes);
                    println!("{} — {p:.0} porções · {} min", r.nome, r.tempo_min);
                    for ing in escalar(r, p) {
                        let (fam, base) = em_base(ing.quantidade, &ing.unidade).unwrap();
                        println!("  {:>10}  {}", formatar_base(fam, base), ing.nome);
                    }
                    println!("Custo estimado: R$ {:.2}", arredondar(custo(r, p)));
                    for (n, passo) in r.passos.iter().enumerate() {
                        println!("{}. {passo}", n + 1);
                    }
                }
                None => {
                    eprintln!("receita não encontrada: {nome}");
                    std::process::exit(1);
                }
            }
        }
        "compras" => mostrar_compras(),
        "converter" => {
            let q: f64 = args.get(1).and_then(|v| v.replace(',', ".").parse().ok()).unwrap_or(f64::NAN);
            let de = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let para = args.get(3).map(|s| s.as_str()).unwrap_or("");
            match converter(q, de, para) {
                Ok(v) => println!("{q} {de} = {} {para}", arredondar(v)),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(caminho, grafico_svg()).expect("escrever gráfico");
            println!("gráfico escrito em {caminho}");
        }
        "serve" => {
            let mut porta = PORTA;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--porta" {
                    porta = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(PORTA);
                    i += 1;
                }
                i += 1;
            }
            servidor::servir(porta);
        }
        outro => {
            eprintln!("comando desconhecido: {outro}");
            ajuda();
            std::process::exit(2);
        }
    }
}
