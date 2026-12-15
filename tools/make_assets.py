#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Desenha o mesmo objeto da UI: livro de receitas manchado, aberto, com
fichas e lista de compras. O vapor da panela sobe ao longo do GIF.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460


def fonte(tamanho, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tamanho)
    return ImageFont.load_default()


def cena(fase=0.0):
    """fase 0..1: vapor subindo e colher mexendo."""
    img = Image.new("RGB", (W, H), (74, 50, 32))
    d = ImageDraw.Draw(img)
    # páginas
    d.rounded_rectangle([36, 26, 412, 434], 8, fill=(253, 246, 227))
    d.rounded_rectangle([414, 26, 790, 434], 8, fill=(250, 240, 214))
    for y in range(66, 425, 30):
        d.line([52, y, 396, y], fill=(238, 224, 189))
        d.line([430, y, 774, y], fill=(238, 224, 189))
    # mancha de café
    d.ellipse([356, 34, 424, 102], outline=(181, 101, 29), width=4)
    d.ellipse([368, 46, 412, 90], outline=(181, 101, 29), width=1)
    # fichas
    for i, rotulo in enumerate(["Bolo de fubá", "Arroz", "Salada"]):
        x = 52 + i * 118
        cor = (255, 253, 244) if i == 0 else (243, 229, 195)
        d.rounded_rectangle([x, 36, x + 112, 66], 6, fill=cor, outline=(201, 177, 131))
        d.text((x + 8, 44), rotulo, font=fonte(13, i == 0), fill=(91, 58, 30))
    d.text((52, 80), "Bolo de fubá — 12 porções", font=fonte(21, True), fill=(91, 58, 30))
    linhas = ["450 g  fubá", "300 g  açúcar", "4,5 un  ovos", "360 ml  leite",
              "180 ml  óleo", "22,5 g  fermento em pó", "", "Custo estimado: R$ 15,18",
              "1. Bata ovos, açúcar, leite e óleo.", "2. Junte o fubá e o fermento.",
              "3. Asse a 180 °C por 35 min."]
    y = 122
    for linha in linhas:
        d.text((58, y), linha, font=fonte(16, linha.startswith("Custo")), fill=(59, 42, 24))
        y += 27
    # página direita: lista de compras
    d.text((436, 48), "Lista de compras", font=fonte(22, True), fill=(91, 58, 30))
    d.text((436, 80), "despensa já descontada", font=fonte(14), fill=(138, 109, 59))
    compras = [("arroz", "640 g"), ("azeite", "55 ml"), ("açúcar", "100 g"),
               ("cebola", "3 un"), ("fubá", "450 g"), ("grão-de-bico", "400 g"),
               ("leite", "360 ml"), ("ovos", "4,5 un")]
    y = 118
    for nome, qtd in compras:
        d.text((442, y), nome, font=fonte(16), fill=(59, 42, 24))
        larg = d.textlength(qtd, font=fonte(16))
        d.text((764 - larg, y), qtd, font=fonte(16), fill=(59, 42, 24))
        y += 28
    d.text((442, y + 8), "Total da feira: R$ 39,43", font=fonte(18, True), fill=(122, 74, 33))
    # panela com vapor (animado)
    cx, cy = 716, 408
    for k in range(3):
        pontos = []
        for t in range(21):
            yy = cy - 34 - t * 2.2 - fase * 14
            xx = cx - 26 + k * 26 + 7 * math.sin(t / 3.2 + fase * 6.28 + k)
            pontos.append((xx, yy))
        d.line(pontos, fill=(170, 150, 120), width=3)
    d.chord([cx - 52, cy - 30, cx + 52, cy + 34], 0, 180, fill=(90, 90, 96))
    d.rectangle([cx - 52, cy - 32, cx + 52, cy - 24], fill=(60, 60, 66))
    ang = fase * 6.28
    d.line([cx, cy - 28, cx + 34 * math.cos(ang), cy - 62 + 6 * math.sin(ang)],
           fill=(122, 74, 33), width=5)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0.35).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q / 12) for q in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
