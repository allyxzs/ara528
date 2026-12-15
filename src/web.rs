//! Interface web do ARA 528: livro de receitas manchado, com fichas.
//! Página única inline, sem CDN/fonte externa. As fichas chamam a API local.

pub const HTML: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 528 — Culinária</title>
<style>
 body{margin:0;background:#4a3220;font-family:Georgia,'Times New Roman',serif;color:#3b2a18}
 .mesa{max-width:1080px;margin:26px auto;padding:0 16px}
 .livro{display:flex;box-shadow:0 24px 60px rgba(0,0,0,.6);border-radius:6px;overflow:hidden}
 .pagina{flex:1;padding:30px 34px;position:relative;
  background:
   radial-gradient(circle at 88% 12%, rgba(181,101,29,.28) 0 42px, transparent 60px),
   radial-gradient(circle at 8% 86%, rgba(122,74,33,.22) 0 30px, transparent 48px),
   repeating-linear-gradient(#fdf6e3,#fdf6e3 29px,#eee0bd 30px)}
 .esquerda{border-right:3px solid #d8c49a;box-shadow:inset -18px 0 24px -18px rgba(0,0,0,.45)}
 .direita{box-shadow:inset 18px 0 24px -18px rgba(0,0,0,.45)}
 h1{margin:0;font-size:30px;color:#7a4a21}
 .slogan{font-style:italic;color:#8a6d3b;margin:4px 0 18px}
 .fichas{display:flex;gap:6px;flex-wrap:wrap;margin-bottom:0}
 .ficha{background:#f3e5c3;border:1px solid #c9b183;border-bottom:0;border-radius:8px 8px 0 0;
  padding:8px 14px;cursor:pointer;font-family:inherit;font-size:15px;color:#5b3a1e}
 .ficha.ativa{background:#fffdf4;font-weight:bold}
 .cartao{background:#fffdf4;border:1px solid #c9b183;padding:18px 20px}
 .cartao h2{margin:0 0 2px;color:#5b3a1e}
 .meta{color:#8a6d3b;font-size:14px}
 ul{line-height:1.75;padding-left:20px}
 ol{line-height:1.6;padding-left:22px}
 label{font-size:14px;color:#5b3a1e}
 input[type=range]{width:220px;vertical-align:middle}
 .custo{font-size:18px;color:#7a4a21}
 table{width:100%;border-collapse:collapse;font-size:15px}
 td{padding:5px 6px;border-bottom:1px dotted #c9b183}
 td.v{text-align:right;font-variant-numeric:tabular-nums}
 .mancha{position:absolute;border:3px solid rgba(181,101,29,.35);border-radius:50%;
  width:74px;height:74px;right:26px;top:22px;pointer-events:none}
 footer{color:#d8c49a;text-align:center;font-size:13px;padding:16px}
 @media(max-width:820px){.livro{flex-direction:column}}
</style></head><body>
<div class="mesa"><div class="livro">
 <div class="pagina esquerda"><div class="mancha"></div>
  <h1>Caderno de Receitas</h1>
  <div class="slogan">ARA 528 · Culinária — receitas, cardápios e compras, na sua cozinha e na sua máquina.</div>
  <div class="fichas" id="fichas"></div>
  <div class="cartao">
   <h2 id="nome">Carregando…</h2>
   <div class="meta" id="meta"></div>
   <p><label>Porções: <b id="nporcoes"></b></label><br>
   <input type="range" id="porcoes" min="1" max="24" step="1"></p>
   <ul id="ingredientes"></ul>
   <div class="custo" id="custo"></div>
   <ol id="passos"></ol>
  </div>
 </div>
 <div class="pagina direita">
  <h1 style="font-size:24px">Lista de compras</h1>
  <div class="slogan">Cardápio da demo: bolo ×12, arroz ×8, salada ×4 — já descontada a despensa (açúcar, azeite, sal).</div>
  <table id="compras"></table>
  <p class="custo" id="total"></p>
  <p style="font-size:14px;color:#8a6d3b">Preços são os digitados nas receitas — sem cotação ao vivo,
  sem IA inventando tempero. Xícara = 240 ml, colher de sopa = 15 ml.</p>
 </div>
</div>
<footer>ARA 528 roda só em 127.0.0.1:5280 — nenhum dado sai desta máquina.</footer></div>
<script>
const brl=v=>'R$ '+v.toFixed(2).replace('.',',');
let receitas=[], atual=null;
function mostrar(r, escalada){
 document.getElementById('nome').textContent=r.nome;
 document.getElementById('meta').textContent=r.tempo_min+' min de preparo · receita original para '+r.porcoes+' porções';
 const ings=escalada?escalada.ingredientes:r.ingredientes;
 document.getElementById('ingredientes').innerHTML=ings.map(i=>
  `<li>${i.formatado||(i.quantidade+' '+i.unidade)} — ${i.nome}</li>`).join('');
 document.getElementById('custo').textContent='Custo estimado: '+brl(escalada?escalada.custo:r.custo);
 document.getElementById('passos').innerHTML=r.passos.map(p=>`<li>${p}</li>`).join('');
}
async function escalar(){
 const n=+document.getElementById('porcoes').value;
 document.getElementById('nporcoes').textContent=n;
 const r=await (await fetch('/api/receita?nome='+encodeURIComponent(atual.nome)+'&porcoes='+n)).json();
 mostrar(atual,r);
}
fetch('/api/demo').then(r=>r.json()).then(d=>{
 receitas=d.receitas;
 document.getElementById('fichas').innerHTML=receitas.map((r,i)=>
  `<button class="ficha${i==0?' ativa':''}" data-i="${i}">${r.nome}</button>`).join('');
 document.querySelectorAll('.ficha').forEach(b=>b.onclick=()=>{
  document.querySelectorAll('.ficha').forEach(x=>x.classList.remove('ativa'));
  b.classList.add('ativa'); atual=receitas[+b.dataset.i];
  const s=document.getElementById('porcoes'); s.value=atual.porcoes; escalar();});
 atual=receitas[0];
 document.getElementById('porcoes').value=atual.porcoes;
 document.getElementById('porcoes').addEventListener('input',escalar);
 escalar();
 document.getElementById('compras').innerHTML=d.compras.map(i=>
  `<tr><td>${i.nome}</td><td>${i.quantidade}</td><td class="v">${brl(i.custo)}</td></tr>`).join('');
 document.getElementById('total').textContent='Total da feira: '+brl(d.total_compras)+
  ' (cardápio completo: '+brl(d.total_cardapio)+')';
});
</script></body></html>
"#;
