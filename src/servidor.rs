//! Servidor local do ARA 528 — só 127.0.0.1:5280, só stdlib.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::nucleo::{
    arredondar, buscar, cardapio_demo, custo, despensa_demo, em_base, escalar, formatar_base,
    lista_compras, receitas_demo,
};
use crate::web::HTML;
use crate::PORTA;

pub fn escapar_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn numero(v: f64) -> String {
    let v = arredondar(v);
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v:.2}")
    }
}

pub fn demo_json() -> String {
    let receitas = receitas_demo();
    let mut partes = Vec::new();
    for r in &receitas {
        let ings: Vec<String> = r
            .ingredientes
            .iter()
            .map(|i| {
                format!(
                    "{{\"nome\":\"{}\",\"quantidade\":{},\"unidade\":\"{}\"}}",
                    escapar_json(&i.nome),
                    numero(i.quantidade),
                    i.unidade
                )
            })
            .collect();
        let passos: Vec<String> = r
            .passos
            .iter()
            .map(|p| format!("\"{}\"", escapar_json(p)))
            .collect();
        partes.push(format!(
            "{{\"nome\":\"{}\",\"porcoes\":{},\"tempo_min\":{},\"custo\":{},\"ingredientes\":[{}],\"passos\":[{}]}}",
            escapar_json(&r.nome),
            numero(r.porcoes),
            r.tempo_min,
            numero(custo(r, r.porcoes)),
            ings.join(","),
            passos.join(",")
        ));
    }
    let cardapio: Vec<(&crate::nucleo::Receita, f64)> = cardapio_demo()
        .iter()
        .map(|(nome, p)| (buscar(&receitas, nome).expect("demo"), *p))
        .collect();
    let compras = lista_compras(&cardapio, &despensa_demo()).expect("demo");
    let itens: Vec<String> = compras
        .iter()
        .map(|i| {
            format!(
                "{{\"nome\":\"{}\",\"quantidade\":\"{}\",\"custo\":{}}}",
                escapar_json(&i.nome),
                formatar_base(i.familia, i.base),
                numero(i.custo)
            )
        })
        .collect();
    let total_compras: f64 = compras.iter().map(|i| i.custo).sum();
    let total_cardapio: f64 = cardapio.iter().map(|(r, p)| custo(r, *p)).sum();
    format!(
        "{{\"receitas\":[{}],\"compras\":[{}],\"total_compras\":{},\"total_cardapio\":{}}}",
        partes.join(","),
        itens.join(","),
        numero(total_compras),
        numero(total_cardapio)
    )
}

pub fn receita_json(nome: &str, porcoes: f64) -> Option<String> {
    let receitas = receitas_demo();
    let r = buscar(&receitas, nome)?;
    let ings: Vec<String> = escalar(r, porcoes)
        .iter()
        .map(|i| {
            let (fam, base) = em_base(i.quantidade, &i.unidade).unwrap();
            format!(
                "{{\"nome\":\"{}\",\"quantidade\":{},\"unidade\":\"{}\",\"formatado\":\"{}\"}}",
                escapar_json(&i.nome),
                numero(i.quantidade),
                i.unidade,
                formatar_base(fam, base)
            )
        })
        .collect();
    Some(format!(
        "{{\"nome\":\"{}\",\"porcoes\":{},\"tempo_min\":{},\"custo\":{},\"ingredientes\":[{}]}}",
        escapar_json(&r.nome),
        numero(porcoes),
        r.tempo_min,
        numero(custo(r, porcoes)),
        ings.join(",")
    ))
}

fn decodificar_url(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 2;
                    }
                    Err(_) => out.push(bytes[i]),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

pub fn servir(porta: u16) {
    let listener = TcpListener::bind(("127.0.0.1", porta)).expect("porta ocupada?");
    println!("ARA 528 Culinária em http://127.0.0.1:{porta} (Ctrl+C para sair)");
    for stream in listener.incoming() {
        if let Ok(mut stream) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&buf[..n]).into_owned();
                let caminho = pedido
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                let (rota, query) = match caminho.split_once('?') {
                    Some((r, q)) => (r.to_string(), q.to_string()),
                    None => (caminho.clone(), String::new()),
                };
                match rota.as_str() {
                    "/" => responder(&mut stream, "200 OK", "text/html; charset=utf-8", HTML),
                    "/api/health" => responder(
                        &mut stream,
                        "200 OK",
                        "application/json; charset=utf-8",
                        &format!("{{\"ok\":true,\"agente\":\"ara528\",\"porta\":{PORTA}}}"),
                    ),
                    "/api/demo" => responder(
                        &mut stream,
                        "200 OK",
                        "application/json; charset=utf-8",
                        &demo_json(),
                    ),
                    "/api/receita" => {
                        let mut nome = String::new();
                        let mut porcoes = 0.0;
                        for par in query.split('&') {
                            if let Some((k, v)) = par.split_once('=') {
                                match k {
                                    "nome" => nome = decodificar_url(v),
                                    "porcoes" => porcoes = v.parse().unwrap_or(0.0),
                                    _ => {}
                                }
                            }
                        }
                        if porcoes <= 0.0 {
                            porcoes = buscar(&receitas_demo(), &nome)
                                .map(|r| r.porcoes)
                                .unwrap_or(1.0);
                        }
                        match receita_json(&nome, porcoes) {
                            Some(json) => responder(
                                &mut stream,
                                "200 OK",
                                "application/json; charset=utf-8",
                                &json,
                            ),
                            None => responder(
                                &mut stream,
                                "404 Not Found",
                                "application/json; charset=utf-8",
                                "{\"erro\":\"receita não encontrada\"}",
                            ),
                        }
                    }
                    _ => responder(
                        &mut stream,
                        "404 Not Found",
                        "application/json; charset=utf-8",
                        "{\"erro\":\"rota não encontrada\"}",
                    ),
                }
            });
        }
    }
}
