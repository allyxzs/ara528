# ARA 528 — Culinária

![Demonstração do Culinária](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 528">

**O caderno de receitas que faz a conta da feira.**

O Culinária guarda suas receitas num arquivo de texto simples (seu,
editável), escala qualquer receita para o número de porções que você
quer, converte unidades de cozinha, estima o custo pelos preços que
você digita e monta a **lista de compras do cardápio** agregando os
ingredientes repetidos e descontando o que já tem na despensa.

> **Honestidade de domínio:** sem IA inventando tempero, sem preço de
> mercado ao vivo, sem nuvem. Os preços são os que você escreve em cada
> receita (R$ por kg, litro ou unidade). Conversões são as usuais —
> xícara = 240 ml, colher de sopa = 15 ml, colher de chá = 5 ml — e
> receita séria se pesa: quando der, use a balança. Tudo local.

![Interface do Culinária](assets/print.png)

## O que ele faz

- **Receitas em texto simples** ([`exemplo/receitas.txt`](exemplo/receitas.txt)):
  nome, porções, tempo, ingredientes com quantidade/unidade/preço e passos.
- **Escala por porções:** bolo de 8 vira bolo de 12 com tudo recalculado.
- **Conversão de unidades:** g↔kg, ml↔l, xícara, colheres — e ele se
  recusa a converter grama em mililitro.
- **Custo estimado** por receita e por cardápio, só com os seus preços.
- **Lista de compras agregada:** azeite do arroz + azeite da salada viram
  um item só; despensa descontada; água da torneira não entra na feira;
  sal que a despensa cobre some da lista.

## Exemplos reais (demo offline, valores conferidos)

Cardápio da demo: bolo de fubá ×12 porções, arroz soltinho ×8, salada
de grão-de-bico ×4.

| Receita | Porções | Tempo | Custo |
|---|---|---|---|
| Bolo de fubá | 12 | 50 min | R$ 15,18 |
| Arroz soltinho | 8 | 25 min | R$ 11,81 |
| Salada de grão-de-bico | 4 | 20 min | R$ 15,74 |
| **Total do cardápio** | | | **R$ 42,73** |

Bolo escalado para 12: **450 g de fubá, 300 g de açúcar, 4,5 ovos,
360 ml de leite, 180 ml de óleo, 22,5 g de fermento**.

Na lista de compras (despensa: 200 g de açúcar, 50 ml de azeite, 100 g
de sal), o azeite cai para **55 ml**, o açúcar para **100 g**, o sal
**some** — e o total da feira fica em **R$ 39,43**.

![Gráfico do custo do cardápio](assets/grafico.svg)

## Como rodar

Só Rust (cargo) da biblioteca padrão — nenhuma crate externa.

```bash
./bin/ara528 demo                          # cardápio + lista de compras
./bin/ara528 receitas                      # lista as receitas de exemplo
./bin/ara528 receita bolo --porcoes 12     # receita escalada com custo
./bin/ara528 compras                       # só a lista de compras
./bin/ara528 converter 2 xicara ml         # 2 xicara = 480 ml
./bin/ara528 grafico                       # regera assets/grafico.svg
./bin/ara528 serve                         # interface web local
```

## Interface web

`./bin/ara528 serve` abre um **livro de receitas manchado** em
`http://127.0.0.1:5280`: fichas por receita, página pautada com mancha
de café, controle de porções que recalcula ingredientes e custo na
hora (API local) e a lista de compras na página ao lado.

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara528","porta":5280}` |
| `GET /api/demo` | receitas, lista de compras e totais da demo |
| `GET /api/receita?nome=bolo&porcoes=12` | receita escalada com custo |

## Testes

```bash
make test    # 8 testes: escala, conversão, compras, parser, gráfico, API
make check   # testes + gráfico byte a byte
```

## Privacidade

Local e privado por desenho: só `127.0.0.1`, sem rede externa, sem
conta, sem nuvem, sem dependências. Suas receitas são um arquivo seu.

## Licença

MIT — veja [LICENSE](LICENSE).
