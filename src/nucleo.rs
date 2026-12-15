//! Núcleo do ARA 528 — Culinária.
//!
//! Receitas em texto simples (arquivo seu), escala por porções, conversão
//! de unidades de cozinha, custo estimado pelos preços que você digita e
//! lista de compras agregada do cardápio, descontando a despensa.
//!
//! Honestidade: sem IA, sem rede, sem preço ao vivo. Conversões de xícara/
//! colher são as usuais (240/15/5 ml) — na cozinha real, pese quando puder.

use std::collections::BTreeMap;

pub const EXEMPLO: &str = include_str!("../exemplo/receitas.txt");

#[derive(Debug, Clone, PartialEq)]
pub struct Ingrediente {
    pub nome: String,
    pub quantidade: f64,
    pub unidade: String,
    /// Preço em R$ por kg (massa), por litro (volume) ou por unidade.
    pub preco: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Receita {
    pub nome: String,
    pub porcoes: f64,
    pub tempo_min: u32,
    pub ingredientes: Vec<Ingrediente>,
    pub passos: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Familia {
    Massa,
    Volume,
    Unidade,
}

/// (família, fator para a base g/ml/unidade)
pub fn unidade_info(unidade: &str) -> Option<(Familia, f64)> {
    Some(match unidade {
        "g" => (Familia::Massa, 1.0),
        "kg" => (Familia::Massa, 1000.0),
        "ml" => (Familia::Volume, 1.0),
        "l" => (Familia::Volume, 1000.0),
        "xicara" => (Familia::Volume, 240.0),
        "colher_sopa" => (Familia::Volume, 15.0),
        "colher_cha" => (Familia::Volume, 5.0),
        "unidade" => (Familia::Unidade, 1.0),
        _ => return None,
    })
}

pub fn converter(quantidade: f64, de: &str, para: &str) -> Result<f64, String> {
    let (fam_de, fator_de) = unidade_info(de).ok_or_else(|| format!("unidade desconhecida: {de}"))?;
    let (fam_para, fator_para) =
        unidade_info(para).ok_or_else(|| format!("unidade desconhecida: {para}"))?;
    if fam_de != fam_para {
        return Err(format!("não converto {de} para {para}: famílias diferentes"));
    }
    Ok(quantidade * fator_de / fator_para)
}

/// Quantidade na base da família (g, ml ou unidade).
pub fn em_base(quantidade: f64, unidade: &str) -> Result<(Familia, f64), String> {
    let (fam, fator) = unidade_info(unidade).ok_or_else(|| format!("unidade desconhecida: {unidade}"))?;
    Ok((fam, quantidade * fator))
}

/// Formata uma quantidade-base de forma legível: 1500 g → "1,5 kg".
pub fn formatar_base(familia: Familia, base: f64) -> String {
    let numero = |v: f64| {
        let s = format!("{v:.2}");
        let s = s.trim_end_matches('0').trim_end_matches('.').replace('.', ",");
        s
    };
    match familia {
        Familia::Massa if base >= 1000.0 => format!("{} kg", numero(base / 1000.0)),
        Familia::Massa => format!("{} g", numero(base)),
        Familia::Volume if base >= 1000.0 => format!("{} l", numero(base / 1000.0)),
        Familia::Volume => format!("{} ml", numero(base)),
        Familia::Unidade => format!("{} un", numero(base)),
    }
}

pub fn analisar_texto(texto: &str) -> Result<Vec<Receita>, String> {
    let mut receitas = Vec::new();
    let mut atual: Option<Receita> = None;
    for (n, linha_bruta) in texto.lines().enumerate() {
        let linha = linha_bruta.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let erro = |m: &str| format!("linha {}: {m}", n + 1);
        if let Some(nome) = linha.strip_prefix("receita:") {
            if let Some(r) = atual.take() {
                receitas.push(r);
            }
            atual = Some(Receita {
                nome: nome.trim().to_string(),
                porcoes: 1.0,
                tempo_min: 0,
                ingredientes: Vec::new(),
                passos: Vec::new(),
            });
            continue;
        }
        let r = atual.as_mut().ok_or_else(|| erro("conteúdo antes da primeira receita"))?;
        if let Some(v) = linha.strip_prefix("porcoes:") {
            r.porcoes = v.trim().parse().map_err(|_| erro("porcoes inválido"))?;
        } else if let Some(v) = linha.strip_prefix("tempo:") {
            r.tempo_min = v.trim().parse().map_err(|_| erro("tempo inválido"))?;
        } else if let Some(v) = linha.strip_prefix("ingrediente:") {
            let (principal, preco) = match v.split_once('|') {
                Some((a, b)) => (a.trim(), Some(b.trim().parse().map_err(|_| erro("preço inválido"))?)),
                None => (v.trim(), None),
            };
            let mut partes = principal.splitn(3, ' ');
            let quantidade: f64 = partes
                .next()
                .and_then(|q| q.replace(',', ".").parse().ok())
                .ok_or_else(|| erro("quantidade inválida"))?;
            let unidade = partes.next().ok_or_else(|| erro("falta a unidade"))?.to_string();
            unidade_info(&unidade).ok_or_else(|| erro("unidade desconhecida"))?;
            let nome = partes.next().ok_or_else(|| erro("falta o nome do ingrediente"))?.trim().to_string();
            r.ingredientes.push(Ingrediente { nome, quantidade, unidade, preco });
        } else if let Some(v) = linha.strip_prefix("passo:") {
            r.passos.push(v.trim().to_string());
        } else {
            return Err(erro("linha não reconhecida"));
        }
    }
    if let Some(r) = atual.take() {
        receitas.push(r);
    }
    if receitas.is_empty() {
        return Err("nenhuma receita encontrada".to_string());
    }
    Ok(receitas)
}

pub fn receitas_demo() -> Vec<Receita> {
    analisar_texto(EXEMPLO).expect("exemplo embutido é válido")
}

pub fn buscar<'a>(receitas: &'a [Receita], trecho: &str) -> Option<&'a Receita> {
    let alvo = trecho.to_lowercase();
    receitas.iter().find(|r| r.nome.to_lowercase().contains(&alvo))
}

/// Ingredientes escalados para `porcoes` (na unidade original de cada um).
pub fn escalar(receita: &Receita, porcoes: f64) -> Vec<Ingrediente> {
    let fator = porcoes / receita.porcoes;
    receita
        .ingredientes
        .iter()
        .map(|i| Ingrediente { quantidade: i.quantidade * fator, ..i.clone() })
        .collect()
}

/// Custo estimado (só ingredientes com preço) para `porcoes`.
pub fn custo(receita: &Receita, porcoes: f64) -> f64 {
    escalar(receita, porcoes)
        .iter()
        .filter_map(|i| {
            let preco = i.preco?;
            let (fam, base) = em_base(i.quantidade, &i.unidade).ok()?;
            let divisor = match fam {
                Familia::Unidade => 1.0,
                _ => 1000.0, // preço por kg / por litro
            };
            Some(base / divisor * preco)
        })
        .sum()
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemCompra {
    pub nome: String,
    pub familia: Familia,
    /// Quantidade-base a comprar (já descontada a despensa).
    pub base: f64,
    pub custo: f64,
}

/// Agrega o cardápio (receita, porções), desconta a despensa
/// (nome, quantidade, unidade) e devolve a lista ordenada por nome.
pub fn lista_compras(
    cardapio: &[(&Receita, f64)],
    despensa: &[(&str, f64, &str)],
) -> Result<Vec<ItemCompra>, String> {
    // chave: (nome minúsculo, família) → (nome exibido, base, custo)
    let mut mapa: BTreeMap<(String, u8), (String, Familia, f64, f64)> = BTreeMap::new();
    let chave_fam = |f: Familia| match f {
        Familia::Massa => 0,
        Familia::Volume => 1,
        Familia::Unidade => 2,
    };
    for (receita, porcoes) in cardapio {
        for ing in escalar(receita, *porcoes) {
            if ing.nome.eq_ignore_ascii_case("água") {
                continue; // água é da torneira, não da feira
            }
            let (fam, base) = em_base(ing.quantidade, &ing.unidade)?;
            let entrada = mapa
                .entry((ing.nome.to_lowercase(), chave_fam(fam)))
                .or_insert_with(|| (ing.nome.clone(), fam, 0.0, 0.0));
            entrada.2 += base;
            if let Some(preco) = ing.preco {
                let divisor = if fam == Familia::Unidade { 1.0 } else { 1000.0 };
                entrada.3 += base / divisor * preco;
            }
        }
    }
    for (nome, quantidade, unidade) in despensa {
        let (fam, base) = em_base(*quantidade, unidade)?;
        if let Some(entrada) = mapa.get_mut(&(nome.to_lowercase(), chave_fam(fam))) {
            let antes = entrada.2;
            entrada.2 = (entrada.2 - base).max(0.0);
            if antes > 0.0 {
                entrada.3 *= entrada.2 / antes;
            }
        }
    }
    Ok(mapa
        .into_values()
        .filter(|(_, _, base, _)| *base > 0.001)
        .map(|(nome, familia, base, custo)| ItemCompra { nome, familia, base, custo })
        .collect())
}

/// Cardápio fixo da demo: (nome, porções) + despensa.
pub fn cardapio_demo() -> Vec<(&'static str, f64)> {
    vec![("Bolo de fubá", 12.0), ("Arroz soltinho", 8.0), ("Salada de grão-de-bico", 4.0)]
}

pub fn despensa_demo() -> Vec<(&'static str, f64, &'static str)> {
    vec![("açúcar", 200.0, "g"), ("azeite", 50.0, "ml"), ("sal", 100.0, "g")]
}

pub fn arredondar(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
