"""Gera assets/print.png e assets/demo.gif do ARA 893 com PIL (offline).

Cena: a rua vista da calçada — parede com lambes, calçada em perspectiva,
stencil no chão, faixa de pedestres e o percurso tracejado com pinos.
O GIF mostra o ponto da intervenção percorrendo a rota.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
ROTA = [(0.10, 0.72), (0.32, 0.60), (0.55, 0.55), (0.74, 0.40), (0.88, 0.26)]


def fonte(tam, mono=False):
    return ImageFont.truetype(MONO if mono else FONTE, tam)


def cena(W, H, progresso=1.0):
    img = Image.new("RGB", (W, H), (203, 191, 165))
    d = ImageDraw.Draw(img)
    # parede com lambes
    parede = int(H * 0.34)
    d.rectangle([0, 0, W, parede], fill=(179, 162, 132))
    for i, (txt, cor) in enumerate([("RIO VIVO", (247, 243, 231)),
                                    ("GIZ!", (242, 193, 78)),
                                    ("LAMBE", (247, 243, 231))]):
        x = int(W * (0.55 + i * 0.15))
        y = int(H * (0.05 + (i % 2) * 0.07))
        d.rectangle([x, y, x + int(W * 0.12), y + int(H * 0.20)],
                    fill=cor, outline=(0, 0, 0), width=1)
        d.text((x + 10, y + 12), txt, font=fonte(int(H * 0.035)), fill=(38, 36, 31))
        for j in range(3):
            d.line([(x + 10, y + int(H * 0.09) + j * 14),
                    (x + int(W * 0.10), y + int(H * 0.09) + j * 14)],
                   fill=(120, 112, 96), width=3)
    d.text((int(W * 0.04), int(H * 0.05)), "ARTE URBANA",
           font=fonte(int(H * 0.085)), fill=(38, 36, 31))
    d.rectangle([int(W * 0.04), int(H * 0.17), int(W * 0.46), int(H * 0.24)],
                fill=(247, 243, 231))
    d.text((int(W * 0.05), int(H * 0.185)), "ARA 893 · intervenção efêmera",
           font=fonte(int(H * 0.032), mono=True), fill=(38, 36, 31))
    # calçada em perspectiva
    d.polygon([(0, parede), (W, parede), (W, int(H * 0.88)), (0, int(H * 0.88))],
              fill=(168, 162, 148))
    for i in range(9):
        x_top = W * i / 8
        x_bot = W * (i / 8 - 0.5) * 1.5 + W / 2
        d.line([(x_top, parede), (x_bot, int(H * 0.88))], fill=(130, 124, 110), width=2)
    for f in (0.45, 0.58, 0.73):
        d.line([(0, H * f), (W, H * f)], fill=(140, 134, 120), width=2)
    # stencil estrela no chão
    cx, cy, r = W * 0.20, H * 0.62, H * 0.055
    pts = []
    for i in range(10):
        ang = -math.pi / 2 + i * math.pi / 5
        rad = r if i % 2 == 0 else r * 0.45
        pts.append((cx + rad * math.cos(ang), cy + rad * math.sin(ang) * 0.6))
    d.polygon(pts, fill=(242, 193, 78), outline=(38, 36, 31))
    # percurso tracejado + pinos
    pts_rota = [(W * x, H * y) for x, y in ROTA]
    total = sum(math.dist(pts_rota[i], pts_rota[i + 1]) for i in range(len(pts_rota) - 1))
    alvo, feito = total * progresso, 0.0
    pos = pts_rota[0]
    for i in range(len(pts_rota) - 1):
        a, b = pts_rota[i], pts_rota[i + 1]
        seg = math.dist(a, b)
        passos = int(seg // 16)
        for k in range(passos):
            t0, t1 = k / passos, min(1.0, (k + 0.55) / passos)
            if feito + seg * t0 <= alvo:
                d.line([(a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0),
                        (a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1)],
                       fill=(217, 79, 48), width=5)
        if feito + seg <= alvo:
            pos = b
        elif feito < alvo:
            t = (alvo - feito) / seg
            pos = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        feito += seg
    for i, (x, y) in enumerate(pts_rota):
        d.ellipse([x - 15, y - 15, x + 15, y + 15], fill=(217, 79, 48),
                  outline=(38, 36, 31), width=3)
        d.text((x - 5, y - 9), str(i + 1), font=fonte(17), fill=(255, 255, 255))
    d.ellipse([pos[0] - 9, pos[1] - 9, pos[0] + 9, pos[1] + 9],
              fill=(255, 255, 255), outline=(38, 36, 31), width=3)
    # faixa de pedestres
    for i in range(7):
        x = i * W // 6
        d.rectangle([x, int(H * 0.88), x + W // 12, H], fill=(232, 228, 218))
    d.rectangle([0, int(H * 0.88), W, int(H * 0.88) + 4], fill=(60, 58, 54))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1280, 720, 1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(640, 360, p / 11) for p in range(12)]
    quadros += [cena(640, 360, 1.0)] * 3
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=240, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
