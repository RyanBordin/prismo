# Peças da torre dos sapos magos, desenhadas aqui (nada do pixelartpack):
# a torre vista de fora (vai na ilhota da lagoa do pântano) e os móveis dos
# andares de dentro. Cores chapadas, sem contorno, luz da esquerda.
import math
import random
from arte import Tela, C, sh, mix

PEDRA = C('#7f7b6c')
PEDRA_E = C('#5c594f')
PEDRA_C = C('#a29d8a')
JUNTA = C('#4a463e')
MUSGO = C('#5f7d43')
MUSGO_E = C('#46602f')
MUSGO_C = C('#7f9c58')
JUNCO = C('#9a8650')
JUNCO_E = C('#73613a')
JUNCO_C = C('#bca66a')
MADEIRA = C('#6e4c30')
MADEIRA_E = C('#4a321f')
MADEIRA_C = C('#8e6a44')
LUZ = C('#f2d27a')
LUZ_C = C('#fff2c0')
MAGIA = C('#c8a8ff')
MAGIA_C = C('#f4ecff')
MAGIA_E = C('#8a6ad8')


# ------------------------------------------------------------- a torre
TORRE_W, TORRE_H = 104, 262
# Altura das duas sacadas (pixels acima da base): os sapos de sentinela
# ficam nelas.
SACADAS = (92, 150)
# A base (de onde mede o pé) e a largura do pé que trava o chão.
PE_TORRE = 30


def torre():
    """A torre vista de fora: base de pedra com raízes e musgo, corpo de
    pedra meio torto que afina pra cima, janelas acesas, duas sacadas de
    madeira, telhado de junco trançado com a ponta torta e uma bolota de
    magia lá no alto."""
    W, H = TORRE_W, TORRE_H
    t = Tela(W, H)
    rr = random.Random(77)
    cx = W / 2
    base = H - 4

    def meio(y):
        # o corpo entorta um pouquinho pra esquerda lá em cima
        k = (base - y) / (base - 60)
        return cx + math.sin(k * 2.2) * 3.0 - k * 2.0

    def raio(y):
        k = (base - y) / (base - 60)
        return 34 - 9 * k

    # Corpo de pedra (de y=60 até a base), em fiadas de 7 px.
    for y in range(60, base + 1):
        m, r = meio(y), raio(y)
        fiada = (base - y) // 7
        off = 5 if fiada % 2 else 0
        for x in range(int(m - r), int(m + r) + 1):
            u = (x - m) / r          # -1 (esquerda, luz) .. 1 (direita)
            if abs(u) > 1:
                continue
            col = PEDRA
            if u > 0.45:
                col = PEDRA_E
            elif u < -0.55:
                col = PEDRA_C
            # juntas: linha de baixo da fiada e os cortes entre as pedras
            larg = 12 * (1 - abs(u) * 0.55)
            if (base - y) % 7 == 0 or ((x - m + off + 40) % max(6, int(larg))) < 1:
                col = JUNTA if u > -0.3 else sh(JUNTA, 1.25)
            t.put(x, y, col)
    # Musgo escorrendo das fiadas e subindo da base.
    for _ in range(70):
        y = rr.randrange(70, base - 4)
        m, r = meio(y), raio(y)
        x = m + rr.uniform(-r * 0.9, r * 0.8)
        n = rr.randrange(2, 7)
        for k in range(n):
            if t.get(x, y + k):
                t.put(x, y + k, MUSGO_E if k == n - 1 else MUSGO)
        if t.get(x + 1, y):
            t.put(x + 1, y, MUSGO_C)
    for x in range(int(cx - 36), int(cx + 37)):
        hgt = int(8 + 6 * math.sin(x * 0.7) + rr.random() * 6)
        for k in range(hgt):
            y = base - k
            if t.get(x, y) and rr.random() < 0.85 - k * 0.04:
                t.put(x, y, MUSGO if k % 3 else MUSGO_E)
    # Cipó subindo pela direita, em zigue-zague, com folhinhas.
    x, y = cx + 22, base - 2
    while y > 80:
        y -= 1
        x += math.sin(y * 0.12) * 0.6
        if t.get(x, y):
            t.put(x, y, MUSGO_E)
            if y % 6 == 0:
                t.put(x - 1, y, MUSGO_C)
                t.put(x + 1, y - 1, MUSGO)
    # Janelas em arco, acesas (luz quente lá dentro).
    for (y, dx) in [(196, -12), (166, 10), (128, -8), (104, 9), (78, -2)]:
        wx = meio(y) + dx
        for k in range(10):
            for j in range(-2, 3):
                if k < 2 and abs(j) == 2:
                    continue
                t.put(wx + j, y + k, LUZ if k > 1 else LUZ_C)
        for j in range(-2, 3):
            t.put(wx + j, y + 10, PEDRA_C)
        t.put(wx - 3, y + 2, JUNTA)
        t.put(wx + 3, y + 2, JUNTA)
    # Porta em arco, de tábuas, no pé, com degrau de pedra.
    dy0 = base - 30
    for y in range(dy0, base - 1):
        for x in range(int(cx - 9), int(cx + 10)):
            u = (x - cx) / 9.5
            k = (y - dy0) / 30
            if k < 0.3 and u * u + ((0.3 - k) / 0.3) ** 2 > 1:
                continue
            col = MADEIRA if (x - int(cx - 9)) % 5 else MADEIRA_E
            if u > 0.6:
                col = sh(col, 0.8)
            t.put(x, y, col)
    for y in range(dy0 - 2, base - 1):
        for x in (cx - 11, cx + 10):
            if y > dy0 + 6:
                t.put(x, y, PEDRA_C if x < cx else PEDRA_E)
    t.put(cx + 5, base - 15, LUZ)
    t.put(cx + 5, base - 14, sh(LUZ, 0.7))
    t.rect(cx - 13, base - 1, cx + 13, base + 2, PEDRA_C)
    t.rect(cx - 13, base + 2, cx + 13, base + 3, PEDRA_E)
    # Raízes grossas abraçando a base.
    for sx, d in [(cx - 34, -1), (cx + 32, 1), (cx - 22, -1), (cx + 20, 1)]:
        x, y = sx, base - rr.randrange(12, 22)
        for k in range(30):
            x += d * (0.4 + k * 0.03)
            y += 0.7
            if y > base + 3:
                break
            t.put(x, y, MADEIRA_E)
            t.put(x, y - 1, MADEIRA)
            t.put(x - d, y - 1, MADEIRA_C)
    # Sacadas de madeira: tábuas em meia-lua na frente, com mureta.
    for alto in SACADAS:
        y = base - alto
        m = meio(y)
        for k in range(6):
            larg = 30 - k * 0.5
            for x in range(int(m - larg), int(m + larg) + 1):
                col = MADEIRA_C if k == 0 else (MADEIRA if k < 4 else MADEIRA_E)
                t.put(x, y + k, col)
        # mureta de varetas com o corrimão
        for x in range(int(m - 30), int(m + 31)):
            t.put(x, y - 9, MADEIRA_C if x < m else MADEIRA)
        for x in range(int(m - 30), int(m + 31), 5):
            for k in range(-8, 0):
                t.put(x, y + k, MADEIRA_E)
        # mãos-francesas embaixo
        for sx in (m - 22, m + 22):
            for k in range(10):
                t.put(sx + (k * 0.6 if sx > m else -k * 0.6) * -1, y + 6 + k, MADEIRA_E)
    # Telhado de junco: cone largo com beiral desfiado e ponta torta.
    topo = (cx - 8, 14)
    beiral = 66
    for y in range(int(topo[1]), beiral + 10):
        k = (y - topo[1]) / (beiral - topo[1])
        k = min(k, 1.0)
        m = topo[0] + (meio(beiral) - topo[0]) * (k ** 0.8)
        r = 3 + 42 * (k ** 1.15)
        for x in range(int(m - r), int(m + r) + 1):
            u = (x - m) / max(r, 1)
            # beiral desfiado (pontas de junco caindo)
            corte = beiral + 3 + 4 * abs(math.sin(x * 1.3)) + (2 if x % 3 == 0 else 0)
            if y > corte:
                continue
            col = JUNCO
            if u > 0.4:
                col = JUNCO_E
            elif u < -0.5:
                col = JUNCO_C
            # fiadas trançadas
            if (y + int(abs(u) * 3)) % 6 == 0:
                col = sh(col, 0.78)
            if (x + y * 2) % 9 == 0 and y < corte - 2:
                col = sh(col, 1.12)
            t.put(x, y, col)
    # Ponta torta (cai pra esquerda) e a bolota de magia.
    px, py = topo
    for k in range(12):
        t.put(px - k * 0.55, py - k * 0.6, JUNCO_E)
        t.put(px - k * 0.55 + 1, py - k * 0.6, JUNCO)
    ox, oy = px - 7, py - 9
    for dy in range(-3, 4):
        for dx in range(-3, 4):
            d2 = dx * dx + dy * dy
            if d2 <= 2:
                t.put(ox + dx, oy + dy, MAGIA_C)
            elif d2 <= 6:
                t.put(ox + dx, oy + dy, MAGIA)
            elif d2 <= 10:
                t.put(ox + dx, oy + dy, MAGIA_E)
    # Bandeirola de folha de aguapé amarrada na ponta.
    for k in range(7):
        t.put(px - 2 + k, py - 3 + (k % 3 == 1), MUSGO_C)
        t.put(px - 2 + k, py - 2, MUSGO)
    return t


# ------------------------------------------------- móveis dos andares
def estante(seed=0, w=30, h=42):
    """Estante de madeira encostada na parede, com livros de lombadas
    coloridas e uns potes."""
    t = Tela(w, h)
    rr = random.Random(seed)
    t.rect(0, 0, w - 1, h - 1, MADEIRA_E)
    t.rect(2, 2, w - 3, h - 3, sh(MADEIRA_E, 0.7))
    t.rect(0, 0, w - 1, 1, MADEIRA_C)
    cores = [C('#8a3a3a'), C('#3a5a8a'), C('#4a7a4a'), C('#8a7a3a'), C('#6a4a7a'), C('#a0703a')]
    for prat in range(4):
        y = 4 + prat * 10
        x = 3
        while x < w - 4:
            if rr.random() < 0.15:
                # pote de vidro
                c = rr.choice([C('#7ab0a0'), C('#b0a06a'), C('#9a80c0')])
                t.rect(x, y + 3, x + 3, y + 7, c)
                t.put(x + 1, y + 4, sh(c, 1.4))
                x += 5
                continue
            lw = rr.choice([2, 2, 3])
            lh = rr.randrange(5, 8)
            c = rr.choice(cores)
            t.rect(x, y + 8 - lh, x + lw - 1, y + 7, c)
            t.put(x, y + 8 - lh, sh(c, 1.3))
            x += lw
        t.rect(1, y + 8, w - 2, y + 9, MADEIRA)
        t.rect(1, y + 8, w - 2, y + 8, MADEIRA_C)
    t.rect(0, 0, 1, h - 1, MADEIRA_C)
    t.rect(w - 2, 0, w - 1, h - 1, sh(MADEIRA_E, 0.85))
    return t


def caldeirao(w=26, h=24):
    t = Tela(w, h)
    F, Fe, Fc = C('#3c3a40'), C('#26242a'), C('#5c5a62')
    # fogo de baixo
    for x in range(5, w - 5):
        hh = 3 + (x * 7) % 4
        for k in range(hh):
            t.put(x, h - 1 - k, C('#e0782a') if k < 2 else C('#f2c04a'))
    t.ellipse(w / 2, h - 10, 11, 8, Fe)
    t.ellipse(w / 2 - 1, h - 11, 10, 7, F)
    t.ellipse(w / 2 - 4, h - 13, 3, 2, Fc)
    # boca e a sopa verde borbulhando
    t.ellipse(w / 2, h - 17, 10, 3, Fc)
    t.ellipse(w / 2, h - 17, 8, 2, C('#7ac05a'))
    for x, y in [(w / 2 - 4, h - 19), (w / 2 + 3, h - 20), (w / 2, h - 21)]:
        t.put(x, y, C('#b8f090'))
    return t


def mesa(w=32, h=22):
    t = Tela(w, h)
    t.rect(1, 2, w - 2, 9, MADEIRA)
    t.rect(1, 2, w - 2, 3, MADEIRA_C)
    t.rect(1, 9, w - 2, 11, MADEIRA_E)
    for x in (3, w - 5):
        t.rect(x, 11, x + 1, h - 1, MADEIRA_E)
    # livro aberto e vela
    t.rect(6, 4, 13, 7, C('#e8e0c8'))
    t.line(9, 4, 9, 7, C('#b0a88a'))
    t.rect(22, 3, 23, 7, C('#f0ead0'))
    t.put(22, 1, LUZ)
    t.put(22, 2, LUZ_C)
    return t


def tapete(w=72, h=46, cor=C('#7a4a5a')):
    t = Tela(w, h)
    t.ellipse(w / 2, h / 2, w / 2, h / 2, sh(cor, 0.8))
    t.ellipse(w / 2, h / 2, w / 2 - 3, h / 2 - 3, cor)
    t.ellipse(w / 2, h / 2, w / 2 - 9, h / 2 - 7, sh(cor, 1.18))
    t.ellipse(w / 2, h / 2, w / 2 - 14, h / 2 - 11, cor)
    for i in range(16):
        a = i / 16 * 2 * math.pi
        t.put(w / 2 + math.cos(a) * (w / 2 - 6), h / 2 + math.sin(a) * (h / 2 - 5), C('#e0c870'))
    return t


def runa(w=84, h=54):
    """Círculo de magia no chão (brilha um pouco)."""
    t = Tela(w, h)
    cx, cy = w / 2, h / 2
    for i in range(160):
        a = i / 160 * 2 * math.pi
        for rx, ry, c in [(w / 2 - 1, h / 2 - 1, MAGIA), (w / 2 - 7, h / 2 - 5, MAGIA_E)]:
            t.put(cx + math.cos(a) * rx, cy + math.sin(a) * ry, c)
    for i in range(90):
        a = i / 90 * 4 * math.pi
        r = 2 + i / 90 * (w / 2 - 12)
        t.put(cx + math.cos(a) * r, cy + math.sin(a) * r * h / w, MAGIA_E if i % 3 else MAGIA)
    for k in range(6):
        a = k / 6 * 2 * math.pi
        ex, ey = cx + math.cos(a) * (w / 2 - 4), cy + math.sin(a) * (h / 2 - 3)
        t.put(ex, ey, MAGIA_C)
        t.put(ex + 1, ey, MAGIA)
    return t


def vaso_aguape(w=16, h=20):
    t = Tela(w, h)
    V = C('#8a5a3a')
    t.rect(3, h - 9, w - 4, h - 1, V)
    t.rect(2, h - 10, w - 3, h - 9, sh(V, 1.2))
    t.rect(w - 6, h - 8, w - 4, h - 1, sh(V, 0.75))
    for a, ln in [(-1.1, 9), (-0.4, 11), (0.3, 10), (1.0, 8)]:
        x, y = w / 2, h - 10
        for k in range(ln):
            x += math.sin(a) * 0.8
            y -= math.cos(a) * 0.9
            t.put(x, y, MUSGO_E)
        t.ellipse(x, y, 2.5, 1.5, MUSGO)
        t.put(x - 1, y - 1, MUSGO_C)
    t.put(w / 2, h - 18, C('#d8a0d0'))
    t.put(w / 2 + 1, h - 18, C('#f0c8e8'))
    return t


def bau(w=22, h=16):
    t = Tela(w, h)
    t.rect(1, 4, w - 2, h - 1, MADEIRA)
    t.rect(1, 1, w - 2, 5, MADEIRA_C)
    t.rect(1, 6, w - 2, 6, MADEIRA_E)
    for x in (4, w - 5):
        t.rect(x, 1, x, h - 1, C('#8a8478'))
    t.rect(w // 2 - 1, 6, w // 2 + 1, 8, C('#d8c060'))
    t.rect(w - 3, 4, w - 2, h - 1, MADEIRA_E)
    return t


def rede(w=44, h=18):
    """Rede de junco trançado (o dormitório dos sapos)."""
    t = Tela(w, h)
    for x in (1, w - 2):
        t.rect(x, 0, x + 1, h - 1, MADEIRA_E)
    for i in range(w - 6):
        x = 3 + i
        u = i / (w - 7)
        y = 4 + math.sin(u * math.pi) * 8
        for k in range(4):
            t.put(x, y + k, JUNCO if k < 3 else JUNCO_E)
        if i % 3 == 0:
            t.put(x, y + 1, JUNCO_C)
    t.ellipse(w / 2 + 4, 10, 4, 2, C('#6a8aa0'))   # travesseirinho
    return t


def pilar_cristal(seed=0, w=16, h=34):
    t = Tela(w, h)
    t.rect(2, h - 6, w - 3, h - 1, PEDRA)
    t.rect(2, h - 6, w - 3, h - 6, PEDRA_C)
    t.rect(w - 5, h - 5, w - 3, h - 1, PEDRA_E)
    pts = [(w / 2, 0), (w - 3, 10), (w - 4, h - 7), (3, h - 7), (2, 9)]
    t.poly(pts, MAGIA_E)
    t.poly([(w / 2, 1), (w / 2 + 1, h - 8), (3, h - 8), (3, 9)], MAGIA)
    t.line(w / 2 - 2, 6, w / 2 - 2, h - 12, MAGIA_C)
    return t


def telescopio(w=24, h=34):
    t = Tela(w, h)
    for dx in (-6, 0, 6):
        t.line(w / 2, h - 16, w / 2 + dx, h - 1, MADEIRA_E)
    t.line(4, h - 12, w - 4, 4, C('#b08a3a'))
    t.line(4, h - 11, w - 4, 5, C('#8a6a2a'))
    t.line(5, h - 13, w - 5, 3, C('#d8b060'))
    t.ellipse(w - 4, 4, 2.5, 2.5, C('#8a6a2a'))
    t.put(w - 4, 4, C('#a0d0f0'))
    return t


def mapa_estrelas(w=36, h=28):
    """Quadro de estrelas pendurado na parede."""
    t = Tela(w, h)
    t.rect(0, 0, w - 1, h - 1, MADEIRA_E)
    t.rect(2, 2, w - 3, h - 3, C('#22284a'))
    rr = random.Random(5)
    pts = [(rr.randrange(4, w - 4), rr.randrange(4, h - 4)) for _ in range(9)]
    for a, b in zip(pts, pts[1:]):
        if rr.random() < 0.6:
            t.line(a[0], a[1], b[0], b[1], C('#3a4478'))
    for x, y in pts:
        t.put(x, y, C('#f0e8b0'))
    return t


def estandarte(cor=C('#5c4a78'), w=14, h=30):
    t = Tela(w, h)
    t.rect(0, 0, w - 1, 1, MADEIRA_E)
    t.rect(1, 2, w - 2, h - 6, cor)
    t.poly([(1, h - 6), (w - 2, h - 6), (w / 2, h - 1)], cor)
    t.rect(w - 4, 2, w - 2, h - 6, sh(cor, 0.75))
    # sapo estilizado: dois olhos e o sorriso
    t.put(w / 2 - 2, 9, C('#c8e090'))
    t.put(w / 2 + 2, 9, C('#c8e090'))
    t.line(w / 2 - 3, 13, w / 2 + 3, 13, C('#c8e090'))
    return t


def jarros(w=28, h=20):
    """Prateleira baixa de jarros e cogumelos do laboratório."""
    t = Tela(w, h)
    t.rect(0, h - 4, w - 1, h - 1, MADEIRA)
    t.rect(0, h - 4, w - 1, h - 4, MADEIRA_C)
    rr = random.Random(9)
    x = 1
    while x < w - 4:
        c = rr.choice([C('#7ab0a0'), C('#b0a06a'), C('#9a80c0'), C('#c07a6a')])
        hh = rr.randrange(6, 12)
        t.rect(x, h - 4 - hh, x + 4, h - 5, c)
        t.rect(x + 1, h - 5 - hh, x + 3, h - 4 - hh, sh(c, 0.7))
        t.put(x + 1, h - 2 - hh, sh(c, 1.4))
        x += 6
    return t


def barril(w=16, h=20):
    t = Tela(w, h)
    t.rect(1, 3, w - 2, h - 2, MADEIRA)
    t.ellipse(w / 2, 3, w / 2 - 1, 3, MADEIRA_C)
    t.ellipse(w / 2, 3, w / 2 - 3, 2, MADEIRA_E)
    for y in (7, h - 6):
        t.rect(1, y, w - 2, y, C('#6a6458'))
    t.rect(w - 4, 4, w - 2, h - 2, MADEIRA_E)
    return t


def cogumelos(w=14, h=12):
    t = Tela(w, h)
    for x, hh, c in [(3, 7, C('#c06a5a')), (8, 10, C('#d8b06a')), (11, 6, C('#9a7ac0'))]:
        t.rect(x, h - hh + 2, x, h - 1, C('#e8e0c8'))
        t.ellipse(x, h - hh + 2, 2.5, 1.6, c)
        t.put(x - 1, h - hh + 1, sh(c, 1.4))
    return t


def luneta_grande(w=30, h=40):
    """A luneta da varanda do topo (fica de pé, apontando pro reino)."""
    t = Tela(w, h)
    for dx in (-8, 0, 8):
        t.line(w / 2, h - 18, w / 2 + dx, h - 1, MADEIRA_E)
        t.line(w / 2 + 1, h - 18, w / 2 + dx + 1, h - 1, MADEIRA)
    t.line(3, h - 16, w - 3, 5, C('#b08a3a'))
    t.line(3, h - 15, w - 3, 6, C('#8a6a2a'))
    t.line(4, h - 17, w - 4, 4, C('#d8b060'))
    t.ellipse(w - 3, 5, 3, 3, C('#8a6a2a'))
    t.put(w - 3, 5, C('#a0d0f0'))
    return t


# nome: (função, pé) — pé = altura do que ocupa o chão (0 = não ocupa,
# -1 = deita no chão).
MOVEIS = {
    'estante_a': (lambda: estante(1), 10),
    'estante_b': (lambda: estante(2, 26, 38), 10),
    'caldeirao': (caldeirao, 10),
    'mesa': (mesa, 8),
    'tapete_roxo': (lambda: tapete(72, 46, C('#5c4a78')), -1),
    'tapete_verde': (lambda: tapete(64, 40, C('#4f6a44')), -1),
    'tapete_vinho': (lambda: tapete(70, 44, C('#7a3e48')), -1),
    'runa': (runa, -1),
    'vaso_aguape': (vaso_aguape, 6),
    'bau': (bau, 8),
    'rede': (rede, 6),
    'pilar_cristal': (lambda: pilar_cristal(1), 8),
    'telescopio': (telescopio, 8),
    'mapa_estrelas': (mapa_estrelas, 0),
    'estandarte': (estandarte, 0),
    'estandarte_verde': (lambda: estandarte(C('#4f6a44')), 0),
    'jarros': (jarros, 6),
    'barril': (barril, 8),
    'cogumelos': (cogumelos, 0),
    'luneta': (luneta_grande, 0),
}
