# A torre dos sapos magos, na ilhota da lagoa grande do pântano. Gera
# native/src/torre.bin (arte toda nossa, vai dentro do exe):
#
#   - a torre vista de fora (o jogo põe ela no pântano na hora de carregar,
#     com a porta, os sapos de sentinela nas sacadas e os pontos dos sapos
#     magos que rondam a beira da lagoa);
#   - os 6 andares de dentro (vistos de cima, redondos, cada um menor que o
#     de baixo), ligados por escadas: sobe pela escada da parede, desce pelo
#     buraco do chão. Por enquanto sem inimigos nem puzzles;
#   - o topo: uma varanda 2D que dá a volta na torre. Andando pra frente e
#     pra trás, a vista gira os 360 graus do reino em camadas (parallax):
#     ao norte a floresta, Rivera e a casa do Prismo; a leste o deserto; ao
#     sul o resto do pântano; a oeste o mar com as ilhas da praia. O céu,
#     o sol, a lua, as estrelas e as luzes das casas vêm na hora, pela hora
#     do dia (native/src/torre.rs).
#
# Uso: python3 gen.py [pasta das prévias]
import math, os, random, struct, sys, zlib
import numpy as np
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from arte import Tela, C, sh, mix, ruido, ruido_ciclico, bayer  # noqa: E402
import pecas  # noqa: E402

SAIDA = os.path.join(AQUI, '..', '..', 'native', 'src', 'torre.bin')
T = 16

# A varanda do topo: o período (uma volta inteira) e a largura da câmera.
VOLTA = 2304
VISTA = 320
TOPO_W, TOPO_H = VOLTA + VISTA, 256
# Camadas do panorama: largura = VOLTA x fator (quanto anda em relação ao
# chão da varanda: as de longe andam menos).
FATORES = {'longe': 0.5, 'meio': 0.75, 'perto': 1.0}
HORIZONTE = 138


# ======================================================== os andares
TEMAS = [
    # nome, raio, chão (claro, escuro), móveis
    ('Saguão', 150, (C('#7b8270'), C('#5f6656')),
     [('tapete_verde', 'meio', 0, 0), ('vaso_aguape', 'borda', 200, 0), ('vaso_aguape', 'borda', 340, 0),
      ('barril', 'borda', 150, 0), ('barril', 'borda', 160, 0), ('bau', 'borda', 25, 0),
      ('estandarte', 'parede', 235, 0), ('estandarte_verde', 'parede', 305, 0)]),
    ('Biblioteca', 140, (C('#7a6e5a'), C('#5c523f')),
     [('tapete_vinho', 'meio', 0, 10), ('mesa', 'meio', -6, -6), ('estante_a', 'parede', 222, 0),
      ('estante_b', 'parede', 250, 0), ('estante_a', 'parede', 290, 0), ('estante_b', 'parede', 318, 0),
      ('vaso_aguape', 'borda', 20, 0), ('bau', 'borda', 160, 0)]),
    ('Laboratório', 132, (C('#6f7a6a'), C('#52594e')),
     [('caldeirao', 'meio', 0, 0), ('jarros', 'parede', 230, 0), ('jarros', 'parede', 300, 0),
      ('mesa', 'borda', 20, 0), ('cogumelos', 'borda', 160, 0), ('barril', 'borda', 150, 0),
      ('estante_b', 'parede', 265, 0), ('cogumelos', 'borda', 45, 0)]),
    ('Dormitório', 124, (C('#7d705e'), C('#5e5444')),
     [('tapete_roxo', 'meio', 0, 0), ('rede', 'borda', 25, 0), ('rede', 'borda', 155, 0),
      ('bau', 'borda', 60, 0), ('bau', 'borda', 120, 0), ('estandarte_verde', 'parede', 250, 0),
      ('vaso_aguape', 'borda', 195, 0)]),
    ('Observatório', 116, (C('#6a6e7e'), C('#4e5160')),
     [('telescopio', 'meio', 8, -4), ('mapa_estrelas', 'parede', 235, 0), ('mapa_estrelas', 'parede', 300, 0),
      ('mesa', 'borda', 160, 0), ('estante_b', 'parede', 268, 0), ('bau', 'borda', 25, 0)]),
    ('Sala do cajado', 108, (C('#6e6478'), C('#514a5a')),
     [('runa', 'meio', 0, 0), ('pilar_cristal', 'borda', 35, 0), ('pilar_cristal', 'borda', 145, 0),
      ('estandarte', 'parede', 240, 0), ('estandarte', 'parede', 300, 0)]),
]
FACE = 44          # altura da parede do fundo que aparece (vista de cima)
SOBE = 330         # ângulo da escada que sobe (na parede, a nordeste)
DESCE = 205        # ângulo do buraco que desce (no chão, a sudoeste)


class Sala:
    def __init__(self, nome, w, h):
        self.nome, self.w, self.h = nome, w, h
        self.img = Tela(w, h, C('#141218'))
        self.solid = np.ones((h // T, w // T), np.uint8)
        self.objs, self.pts, self.portas = [], [], []
        self.camera = 288


def andar(n):
    """O andar `n` (1 = térreo, com a porta pro pântano)."""
    nome, R, (chao, chao_e), moveis = TEMAS[n - 1]
    ry = R * 0.78
    W = int(math.ceil((2 * R + 72) / T)) * T
    H = int(math.ceil((2 * ry + FACE + 72) / T)) * T
    s = Sala(f'torre_{n}', W, H)
    cx, cy = W / 2, H / 2 + FACE / 2
    ys, xs = np.mgrid[0:H, 0:W]
    dentro = ((xs + 0.5 - cx) / R) ** 2 + ((ys + 0.5 - cy) / ry) ** 2 <= 1
    face = (((xs + 0.5 - cx) / R) ** 2 + ((ys + 0.5 - cy + FACE) / ry) ** 2 <= 1) & ~dentro & (ys < cy)
    borda = (((xs + 0.5 - cx) / (R + 12)) ** 2 + ((ys + 0.5 - cy + FACE / 2) / (ry + FACE / 2 + 12)) ** 2 <= 1)
    borda &= ~dentro & ~face
    a = s.img.a
    rr = random.Random(n * 31)
    # Topo da parede (anel de pedra em volta).
    rn = ruido(W, H, 6, n * 7)
    pedra = np.array(pecas.PEDRA_C)
    a[borda, :3] = np.where((rn[borda] > 0.6)[:, None], np.array(sh(pecas.PEDRA_C, 1.08)), pedra)
    # Parede do fundo: tijolos em fiadas, mais escura embaixo, musgo.
    for y in range(H):
        for x in range(W):
            if not face[y, x]:
                continue
            top = cy - FACE - ry * math.sqrt(max(0.0, 1 - ((x + 0.5 - cx) / R) ** 2))
            k = (y - top) / FACE
            fi = int((y - top) // 7)
            junta = int(y - top) % 7 == 6 or (int(x + (4 if fi % 2 else 0)) % 13 == 0)
            col = mix(pecas.PEDRA, pecas.PEDRA_E, min(1.0, k * 0.9))
            if junta:
                col = sh(col, 0.72)
            if rn[y, x] > 0.74 and k > 0.5:
                col = pecas.MUSGO_E
            a[y, x, :3] = col
    # Chão de lajes (células irregulares) com juntas escuras.
    pts = [(rr.uniform(0, W), rr.uniform(0, H)) for _ in range(int(W * H / 220))]
    P = np.array(pts)
    flat = np.stack([xs.ravel() + 0.5, ys.ravel() + 0.5], 1)
    best = np.full(W * H, 1e9)
    second = np.full(W * H, 1e9)
    lab = np.zeros(W * H, int)
    for i, (px, py) in enumerate(pts):
        d = (flat[:, 0] - px) ** 2 + ((flat[:, 1] - py) * 1.25) ** 2
        upd = d < best
        second = np.where(upd, best, np.minimum(second, d))
        lab = np.where(upd, i, lab)
        best = np.where(upd, d, best)
    edge = (np.sqrt(second) - np.sqrt(best) < 1.3).reshape(H, W)
    tons = np.array([mix(chao, chao_e, rr.random() * 0.45) for _ in pts])
    cor = tons[lab].reshape(H, W, 3)
    rn2 = ruido(W, H, 3, n * 11 + 1)
    cor = np.where((rn2 > 0.72)[..., None], (cor * 1.07).clip(0, 255), cor)
    a[dentro, :3] = cor[dentro]
    a[dentro & edge, :3] = np.array(sh(chao_e, 0.8))
    # sombra da parede no chão (faixa de cima, pontilhada)
    sombra = dentro & ~((((xs + 0.5 - cx) / R) ** 2 + ((ys + 0.5 - cy - 8) / ry) ** 2) <= 1) & (ys < cy)
    b = bayer(H, W)
    a[sombra & (b < 0.5), :3] = (a[sombra & (b < 0.5), :3] * 0.82).astype(np.uint8)
    # Chão andável.
    for r in range(H // T):
        for c in range(W // T):
            if dentro[r * T:(r + 1) * T, c * T:(c + 1) * T].mean() >= 0.7:
                s.solid[r, c] = 0

    def no_chao(ang, f=0.8):
        t = math.radians(ang)
        return cx + math.cos(t) * R * f, cy + math.sin(t) * ry * f

    def na_parede(ang):
        t = math.radians(ang)
        x = cx + math.cos(t) * R * 0.92
        top = cy - ry * math.sqrt(max(0.0, 1 - ((x - cx) / R) ** 2))
        return x, top
    usados = []
    # Escada que sobe: um arco na parede do fundo com os degraus subindo
    # em caracol para a esquerda.
    if n <= 6:
        ex, etop = na_parede(SOBE)
        for k in range(FACE - 2):
            y = int(etop - FACE + 2 + k)
            larg = 11 if k > 6 else int(11 * math.sqrt(max(0, 1 - ((6 - k) / 7) ** 2)))
            for x in range(int(ex - larg), int(ex + larg)):
                if 0 <= y < H and 0 <= x < W:
                    a[y, x, :3] = C('#26222c')
        for k in range(6):
            y = int(etop - 4 - k * 6)
            x0 = ex - 10 + k * 0.5
            for x in range(int(x0), int(ex + 10 - k * 2.4)):
                for j in range(3):
                    if 0 <= y + j < H:
                        a[y + j, x, :3] = sh(pecas.PEDRA_C, 1.0 - k * 0.09) if j == 0 else sh(pecas.PEDRA, 0.9 - k * 0.08)
        s.portas.append(('torre_topo' if n == 6 else f'torre_{n + 1}', 'de_baixo', int(ex - 10), int(etop) - 2, 20, 18))
        # o chão ao pé da escada é andável (a beira redonda às vezes não é)
        for r in range(int(etop) // T, int(etop + 16) // T + 1):
            for c in range(int(ex - 8) // T, int(ex + 8) // T + 1):
                s.solid[r, c] = 0
        s.pts.append(('de_cima', int(ex - 4), int(etop + 34)))
        usados.append((ex, etop + 10, 40))
    # Buraco que desce (andares de cima) ou a porta da frente (térreo).
    if n >= 2:
        hx, hy = no_chao(DESCE, 0.62)
        for y in range(int(hy - 14), int(hy + 15)):
            for x in range(int(hx - 22), int(hx + 23)):
                u, v = (x + 0.5 - hx) / 22, (y + 0.5 - hy) / 13
                d = u * u + v * v
                if d <= 1:
                    # degraus em caracol descendo pro escuro
                    ang = math.atan2(v, u)
                    deg = int((ang + math.pi) / (2 * math.pi) * 8)
                    fundo = d < 0.35
                    col = C('#1c1a22') if fundo else sh(pecas.PEDRA, 0.95 - deg * 0.07 - (0 if d > 0.75 else 0.15))
                    if not fundo and abs(((ang + math.pi) / (2 * math.pi) * 8) % 1) < 0.12:
                        col = sh(col, 0.7)
                    a[y, x, :3] = col
                elif d <= 1.25:
                    a[y, x, :3] = pecas.PEDRA_C if v < 0 else pecas.PEDRA_E
        s.portas.append((f'torre_{n - 1}', 'de_cima', int(hx - 8), int(hy - 5), 16, 10))
        s.pts.append(('de_baixo', int(hx + 30), int(hy - 22)))
        usados.append((hx, hy, 46))
    else:
        # Porta da frente, no sul: tábuas no vão da parede, luz do dia.
        px, py = cx, cy + ry
        for y in range(int(py - 6), int(py + 14)):
            for x in range(int(px - 13), int(px + 14)):
                if 0 <= y < H and 0 <= x < W:
                    a[y, x, :3] = pecas.MADEIRA_E if (x - int(px - 13)) % 5 == 0 else pecas.MADEIRA
        for x in range(int(px - 15), int(px + 16)):
            a[int(py + 13), x, :3] = pecas.PEDRA_E
        for r in range(int(py - 6) // T, min(H // T, int(py + 14) // T + 1)):
            for c in range(int(px - 12) // T, int(px + 12) // T + 1):
                s.solid[r, c] = 0
        s.portas.append(('pantano', 'de_torre', int(px - 12), int(py + 2), 24, 10))
        s.pts.append(('de_pantano', int(px), int(py - 26)))
        usados.append((px, py - 10, 44))
    s.pts.append(('entrada', int(cx), int(cy + ry * 0.3)))
    # Inimigos: sapinhos magos nos andares do meio; o arquimago (o chefão)
    # no último andar, em cima da runa, antes da varanda.
    if 2 <= n <= 5:
        for ang in [(40, 140, 260), (20, 160), (60, 120, 300), (30, 150, 270)][n - 2]:
            x, y = no_chao(ang, 0.55)
            s.pts.append(('m_sapo_mago', int(x), int(y)))
    if n == 6:
        s.pts.append(('m_sapo_arquimago', int(cx), int(cy + 4)))
    # Móveis.
    for peca, onde, p1, p2 in moveis:
        im = PECAS[peca]
        w, h = im.w, im.h
        if onde == 'meio':
            x, y = cx + p1, cy + p2 + h / 2
        elif onde == 'parede':
            x, top = na_parede(p1)
            y = top + 4 if PECA_PE[peca] > 0 else top - 6
        else:
            x, y = no_chao(p1, 0.78)
        if any(math.hypot(x - ux, y - uy) < ur for ux, uy, ur in usados):
            continue
        s.objs.append((peca, int(x - w / 2), int(y - h)))
    return s


# ======================================================== o topo (2D)
def ciclico(fn, w):
    """Chama fn(x) e devolve x módulo w (para desenhar sem emenda)."""
    return lambda x: fn(x % w)


def parapeito_e_chao(t):
    """A varanda do topo: mureta de pedra com ameias atrás, o chão de lajes
    onde o gato anda e a beira da frente. O que fica em cima da mureta é
    transparente: lá aparece o panorama."""
    a = t.a
    W, H = t.w, t.h
    rn = ruido_ciclico(VOLTA, H, 8, 404)
    rn = np.concatenate([rn, rn[:, :VISTA]], 1)
    for x in range(W):
        xm = x % VOLTA
        ameia = (xm % 32) < 16
        topo = 182 if ameia else 198
        for y in range(topo, 222):
            k = (y - topo) / (222 - topo)
            fi = (y - 182) // 7
            junta = (y - 182) % 7 == 6 or ((xm + (5 if fi % 2 else 0)) % 14 == 0)
            col = mix(pecas.PEDRA_C, pecas.PEDRA, min(1.0, k * 1.6))
            if y == topo or y == topo + 1:
                col = sh(pecas.PEDRA_C, 1.12)
            if ameia and (xm % 32) in (0, 15):
                col = sh(col, 0.85)
            if junta:
                col = sh(col, 0.74)
            if rn[y, x] > 0.7 and y > topo + 4:
                col = pecas.MUSGO if rn[y, x] < 0.8 else pecas.MUSGO_E
            a[y, x, :3] = col
            a[y, x, 3] = 255
        # sombra da mureta no chão e o chão de lajes
        for y in range(222, H):
            lx = (xm + (11 if ((y - 222) // 9) % 2 else 0)) % 22
            col = C('#8a8676') if y < 248 else C('#6a6658')
            if (y - 222) % 9 == 8 or lx == 0:
                col = sh(col, 0.8)
            if y < 226 and (x + y) % 2 == 0:
                col = sh(col, 0.75)
            if rn[y, x] > 0.76 and y < 248:
                col = sh(col, 1.07)
            if y >= 250:
                col = C('#4e4a40') if y < 253 else C('#3a372f')
            a[y, x, :3] = col
            a[y, x, 3] = 255


ALCAPAO_X = 1300


def topo():
    s = Sala('torre_topo', TOPO_W, TOPO_H)
    s.camera = VISTA
    s.img = Tela(TOPO_W, TOPO_H)
    parapeito_e_chao(s.img)
    a = s.img.a
    # Alçapão aberto (com a escadinha descendo).
    x0, y0 = ALCAPAO_X - 12, 224
    for y in range(y0, y0 + 12):
        for x in range(x0, x0 + 24):
            a[y, x, :3] = C('#1c1a22') if 1 < x - x0 < 22 and y - y0 > 1 else pecas.MADEIRA_E
    for k in range(3):
        a[y0 + 4 + k * 3, x0 + 4:x0 + 20, :3] = sh(pecas.MADEIRA, 1.0 - k * 0.2)
    for y in range(y0 - 14, y0 + 1):    # a tampa aberta, de pé atrás
        for x in range(x0 + 1, x0 + 23):
            a[y, x, :3] = pecas.MADEIRA if (x - x0) % 5 else pecas.MADEIRA_E
            a[y, x, 3] = 255
    s.solid[:] = 1
    s.solid[14:16, 1:-1] = 0
    s.portas.append(('torre_6', 'de_cima', ALCAPAO_X - 8, y0 + 2, 16, 6))
    s.pts.append(('de_baixo', ALCAPAO_X + 40, 244))
    s.pts.append(('entrada', ALCAPAO_X + 40, 244))
    # Lunetas e vasos ao longo da varanda (só no meio: as pontas são a
    # emenda da volta).
    for x, peca in [(520, 'luneta'), (900, 'vaso_aguape'), (1460, 'vaso_aguape'), (1720, 'luneta'),
                    (2150, 'vaso_aguape')]:
        im = PECAS[peca]
        s.objs.append((peca, x - im.w // 2, 230 - im.h))
    return s


# ======================================================== o panorama
def camadas():
    """As camadas do panorama, cada uma com a largura de uma volta inteira
    (`VOLTA` x fator): longe, meio e perto, mais as luzes que acendem de
    noite (pontos que brilham, sem tom da noite) em cima de cada uma."""
    Lf, Lm, Lp = (int(VOLTA * FATORES[k]) for k in ('longe', 'meio', 'perto'))
    H = TOPO_H
    longe, luz_longe = Tela(Lf, H), []
    meio, luz_meio = Tela(Lm, H), []
    perto, luz_perto = Tela(Lp, H), []
    rr = random.Random(2026)

    def col_de(graus, L):
        return int(round((graus % 360) / 360 * L)) % L

    def ang_dist(x, centro, L):
        d = abs((x - centro + L / 2) % L - L / 2)
        return d / L * 360

    # ---------------- longe: serras, Rivera, a casa, o deserto, o mar
    HZ = HORIZONTE
    serra = ruido_ciclico(Lf, 1, 60, 7, 3)[0]
    serra2 = ruido_ciclico(Lf, 1, 24, 8, 2)[0]
    AZUL, AZUL_E = C('#7f93ae'), C('#6c7f9c')
    for x in range(Lf):
        ang = x / Lf * 360
        # serras azuladas ao fundo (mais altas no norte e no noroeste)
        alto = 10 + 26 * serra[x] + 8 * serra2[x]
        alto *= 0.35 + 0.65 * max(0.0, math.cos(math.radians(ang + 25)))
        mar_o = ang_dist(x, col_de(275, Lf), Lf) < 55
        if mar_o:
            alto = 0
        for y in range(int(HZ - alto), HZ + 1):
            k = (y - (HZ - alto)) / max(alto, 1)
            longe.put(x, y, AZUL if k < 0.3 or serra2[(x * 3 + y) % Lf] > 0.45 else AZUL_E)
    # chão lá longe, do horizonte pra baixo (some atrás da camada do meio)
    for x in range(Lf):
        d_e = ang_dist(x, col_de(95, Lf), Lf)
        base = C('#c8aa6c') if d_e < 60 else C('#748a6a')
        for y in range(HZ, HZ + 40):
            longe.put(x, y, base if (x + y) % 7 else sh(base, 0.94))
    # mar a oeste (do horizonte pra baixo)
    for x in range(Lf):
        if ang_dist(x, col_de(275, Lf), Lf) < 70:
            for y in range(HZ, HZ + 30):
                c = C('#6f9fc0') if (y - HZ) < 2 else C('#5c8db2')
                if (x * 7 + y * 13) % 53 == 0:
                    c = C('#a8d0e4')
                longe.put(x, y, c)
    # ilhas do arquipélago (praia), com coqueiros, e um farol
    for ang, w, h in [(242, 30, 9), (258, 18, 6), (281, 40, 12), (300, 22, 7), (314, 14, 5)]:
        c0 = col_de(ang, Lf)
        for dx in range(-w // 2, w // 2 + 1):
            u = dx / (w / 2)
            hh = h * math.sqrt(max(0.0, 1 - u * u))
            for y in range(int(HZ - hh), HZ + 1):
                longe.put((c0 + dx) % Lf, y, C('#7a9a74') if y < HZ - 1 else C('#d8cc9a'))
        for p in range(max(1, w // 14)):
            px = (c0 - w // 4 + p * 9) % Lf
            for k in range(int(h * 0.8) + 4):
                longe.put(px + (k > 6), HZ - h + 2 - k, C('#6a5a40'))
            top = HZ - h + 2 - int(h * 0.8) - 4
            for dx, dy in [(-3, 1), (-2, 0), (-1, 0), (1, 0), (2, 0), (3, 1), (0, -1)]:
                longe.put(px + 1 + dx, top + dy, C('#4f7a4a'))
    fx = col_de(281, Lf) + 12
    for k in range(18):
        longe.put(fx, HZ - 12 - k, C('#e8e4da') if (k // 4) % 2 == 0 else C('#c05a4a'))
        longe.put(fx + 1, HZ - 12 - k, C('#c8c4ba') if (k // 4) % 2 == 0 else C('#9a4a3a'))
    luz_longe.append(('farol', fx, HZ - 31))
    # deserto a leste: dunas douradas, platôs vermelhos, ruínas, oásis
    for x in range(Lf):
        d = ang_dist(x, col_de(95, Lf), Lf)
        if d < 60:
            k = 1 - d / 60
            alto = (6 + 6 * math.sin(x * 0.09) + 4 * math.sin(x * 0.23 + 1)) * (0.4 + 0.6 * k)
            for y in range(int(HZ - alto), HZ + 1):
                c = C('#e0be7a') if (y - (HZ - alto)) < 2 else C('#cca462')
                longe.put(x, y, c)
    for ang, w, h in [(78, 26, 18), (104, 34, 13), (118, 16, 22)]:
        c0 = col_de(ang, Lf)
        for dx in range(-w // 2, w // 2 + 1):
            for y in range(HZ - h, HZ + 1):
                lado = dx > w // 2 - 4
                c = C('#b8704a') if not lado else C('#94573a')
                if y == HZ - h:
                    c = C('#d08a5a')
                if (y - (HZ - h)) % 5 == 4:
                    c = sh(c, 0.88)
                longe.put((c0 + dx) % Lf, y, c)
    for ang in (88, 90.5, 93):
        c0 = col_de(ang, Lf)
        for k in range(9):
            longe.put(c0, HZ - 4 - k, C('#d8c8a8'))
        longe.put(c0 - 1, HZ - 13, C('#d8c8a8'))
        longe.put(c0 + 1, HZ - 13, C('#d8c8a8'))
    c0 = col_de(110, Lf)
    for p in range(3):
        px = c0 + p * 5
        for k in range(7 + p):
            longe.put(px, HZ - 2 - k, C('#6a5a40'))
        for dx, dy in [(-3, 1), (-2, 0), (-1, 0), (1, 0), (2, 0), (3, 1)]:
            longe.put(px + dx, HZ - 9 - p + dy, C('#5a8a4a'))
    luz_longe.append(('fogueira', col_de(100, Lf), HZ - 2))
    # Rivera ao norte: muralha, telhados, a torre da igreja, a cúpula da
    # prefeitura e o farolzinho do cais. Janelas acendem de noite.
    rv = col_de(4, Lf)
    morro = 16
    for dx in range(-130, 131):
        u = dx / 130
        hh = morro * math.sqrt(max(0.0, 1 - u * u)) + 2
        for y in range(int(HZ - hh), HZ + 1):
            longe.put((rv + dx) % Lf, y, C('#7a8a70') if (dx + y) % 4 else C('#6c7c62'))
    casas = []
    x = -112
    while x < 112:
        w = rr.randrange(7, 14)
        h = rr.randrange(8, 18) + int(10 * math.cos(x / 112 * math.pi / 2))
        base = HZ - int(morro * math.sqrt(max(0.0, 1 - (x / 130) ** 2)))
        casas.append((x, w, h, base))
        x += w - rr.randrange(0, 3)
    for x, w, h, base in casas:
        parede = rr.choice([C('#e0d6c0'), C('#d8c8a8'), C('#cfc0a8'), C('#e6dcc8')])
        telha = rr.choice([C('#b0584a'), C('#a04a40'), C('#c06a50')])
        for dx in range(w):
            for y in range(base - h, base + 1):
                longe.put((rv + x + dx) % Lf, y, parede if dx < w - 2 else sh(parede, 0.86))
        for k in range(w // 2 + 1):
            for dx in range(k, w - k):
                longe.put((rv + x + dx) % Lf, base - h - k, telha if dx < w - k - 1 else sh(telha, 0.8))
        for jy in range(base - h + 3, base - 1, 5):
            for jx in range(2, w - 2, 4):
                longe.put((rv + x + jx) % Lf, jy, C('#7a6e60'))
                luz_longe.append(('janela', (rv + x + jx) % Lf, jy))
    # igreja e prefeitura
    ig = rv - 30
    for k in range(40):
        for dx in range(-4, 5):
            if k < 30 or abs(dx) <= (40 - k) // 3:
                longe.put((ig + dx) % Lf, HZ - 14 - k, C('#e6dcc8') if dx < 3 else C('#c8bca8'))
    longe.put(ig, HZ - 56, C('#d8b060'))
    longe.put(ig, HZ - 57, C('#d8b060'))
    luz_longe.append(('janela', ig, HZ - 30))
    pf = rv + 28
    for dx in range(-14, 15):
        for y in range(HZ - 32, HZ - 12):
            longe.put((pf + dx) % Lf, y, C('#e8e0cc') if dx < 10 else C('#cbc2ae'))
        hh = int(12 * math.sqrt(max(0.0, 1 - (dx / 14) ** 2)))
        for y in range(HZ - 32 - hh, HZ - 32):
            longe.put((pf + dx) % Lf, y, C('#6a9a8a') if dx < 6 else C('#557e70'))
    for jx in range(-10, 11, 5):
        luz_longe.append(('janela', (pf + jx) % Lf, HZ - 22))
    # a casa do Prismo, menor, no morrinho a noroeste, com o jardim
    cs = col_de(338, Lf)
    for dx in range(-26, 27):
        hh = 7 * math.sqrt(max(0.0, 1 - (dx / 26) ** 2)) + 1
        for y in range(int(HZ - hh), HZ + 1):
            longe.put((cs + dx) % Lf, y, C('#7f9a6a'))
    for dx in range(-6, 7):
        for y in range(HZ - 17, HZ - 6):
            longe.put((cs + dx) % Lf, y, C('#eadfc6') if dx < 5 else C('#cdbfa6'))
    for k in range(8):
        for dx in range(-8 + k, 9 - k):
            longe.put((cs + dx) % Lf, HZ - 17 - k, C('#5a7ab0') if dx < 7 - k else C('#48639a'))
    longe.put(cs - 2, HZ - 12, C('#7a6e60'))
    luz_longe.append(('casa', cs - 2, HZ - 12))
    luz_longe.append(('casa', cs - 1, HZ - 12))
    for dx in (-14, -10, 12, 17):
        for k in range(5):
            longe.put(cs + dx, HZ - 7 - k, C('#5a7a4a'))
        longe.ellipse(cs + dx, HZ - 13, 3, 3, C('#6a8a54'))

    # ---------------- meio: a floresta, o cerrado, o resto do brejo, a praia
    cop = ruido_ciclico(Lm, 1, 14, 21, 2)[0]
    cop2 = ruido_ciclico(Lm, 1, 5, 22, 1)[0]
    tex = ruido_ciclico(Lm, H, 6, 23, 2)
    tex2 = ruido_ciclico(Lm, H, 2, 24, 1)
    BY = bayer(H, Lm)

    def tipo_meio(x):
        if ang_dist(x, col_de(275, Lm), Lm) < 48:
            return 'praia'
        if ang_dist(x, col_de(95, Lm), Lm) < 42:
            return 'cerrado'
        if ang_dist(x, 0, Lm) < 80:
            return 'mata'
        return 'brejo'
    tipos = [tipo_meio(x) for x in range(Lm)]
    VERDES = {'mata': C('#4f7a46'), 'brejo': C('#4a6a48')}
    for x in range(Lm):
        tp = tipos[x]
        if tp == 'praia':
            areia = HZ + 14 + 3 * math.sin(x * 0.05)
            for y in range(HZ + 2, int(areia)):
                c = C('#5c8db2') if tex2[y, x] < 0.8 else C('#8cbcd8')
                if y == int(areia) - 1:
                    c = C('#e8f0f0')
                meio.put(x, y, c)
            for y in range(int(areia), H):
                k = y - int(areia)
                c = C('#e4d2a0') if k < 5 else (C('#a8a870') if tex[y, x] > 0.45 else C('#90985e'))
                meio.put(x, y, c)
            continue
        if tp == 'cerrado':
            top = HZ + 8 - 5 * cop[x] + 2 * math.sin(x * 0.04)
            for y in range(int(top), H):
                v = tex[y, x] + (BY[y, x] - 0.5) * 0.12
                c = C('#d2b878') if y - top < 2 else (C('#bca064') if v > 0.5 else C('#a88e56'))
                # cristas de duna (linhas curvas)
                if abs(((y - top) - 6 * math.sin(x * 0.03 + y * 0.05)) % 11) < 0.8:
                    c = C('#d8c088')
                meio.put(x, y, c)
            continue
        verde = VERDES[tp]
        top = HZ + 6 - 18 * cop[x] - 6 * cop2[x]
        for y in range(int(top), H):
            v = tex[y, x] + (BY[y, x] - 0.5) * 0.16
            c = sh(verde, 1.18) if v > 0.62 else (verde if v > 0.38 else sh(verde, 0.8))
            meio.put(x, y, c)
    # copas em fileiras: pequenas lá no fundo, maiores mais perto
    for _ in range(int(Lm * 2.2)):
        x = rr.randrange(Lm)
        if tipos[x] in ('praia', 'cerrado'):
            if tipos[x] == 'cerrado' and rr.random() < 0.05:
                top = HZ + 8 - 5 * cop[x]
                y = rr.uniform(top + 4, 200)
                for k in range(4):
                    meio.put(x, y - k, C('#6a5a40'))
                meio.ellipse(x, y - 5, 3, 2, C('#7a8a4a'))
            continue
        top = HZ + 6 - 18 * cop[x] - 6 * cop2[x]
        y = rr.uniform(top + 1, 200)
        k = (y - top) / max(1, 200 - top)
        r = 2.5 + k * 6 + rr.uniform(0, 2)
        base = sh(VERDES[tipos[x]], rr.uniform(0.85, 1.12))
        meio.ellipse(x, y, r, r * 0.75, sh(base, 0.82))
        meio.ellipse(x - r * 0.15, y - r * 0.15, r * 0.8, r * 0.6, base)
        meio.ellipse(x - r * 0.35, y - r * 0.35, r * 0.35, r * 0.25, sh(base, 1.25))
    # ---------------- perto: as copas do pântano em volta da lagoa
    agua = ruido_ciclico(Lp, H, 5, 32, 2)
    for x in range(Lp):
        for y in range(180, H):
            v = agua[y, x]
            c = C('#3f5a52') if v < 0.66 else (C('#4c6a60') if v < 0.78 else C('#7a9a8e'))
            perto.put(x, y, c)
    pc = ruido_ciclico(Lp, 1, 40, 31, 3)[0]
    for _ in range(int(Lp * 1.3)):
        x = rr.randrange(Lp)
        if pc[x] < 0.38:
            continue
        topo = 168 + (1 - pc[x]) * 24 + rr.uniform(-3, 3)
        y = rr.uniform(topo, 204)
        r = rr.uniform(6, 13) * (0.8 + (y - topo) / 60)
        cor = rr.choice([C('#35533a'), C('#3c5c40'), C('#2f4a34'), C('#44663f')])
        perto.ellipse(x, y, r, r * 0.72, sh(cor, 0.8))
        perto.ellipse(x - r * 0.12, y - r * 0.12, r * 0.85, r * 0.6, cor)
        perto.ellipse(x - r * 0.35, y - r * 0.3, r * 0.4, r * 0.28, sh(cor, 1.25))
        if rr.random() < 0.06:
            # árvore morta espetada por cima
            for k in range(int(r * 1.6)):
                perto.put(x + (k // 5), int(y - r * 0.5) - k, C('#4a3e32'))
            perto.put(x + 2, int(y - r * 1.5), C('#4a3e32'))
            perto.put(x - 2, int(y - r * 1.3), C('#4a3e32'))
    # aguapés na lagoa (onde aparece entre as copas), vagalumes de noite
    for _ in range(500):
        x, y = rr.randrange(Lp), rr.randrange(184, 204)
        if perto.get(x, y) in (C('#3f5a52'), C('#4c6a60'), C('#7a9a8e')):
            perto.put(x, y, C('#5a8a4a'))
            perto.put(x + 1, y, C('#6a9a54'))
    for _ in range(120):
        luz_perto.append(('vagalume', rr.randrange(Lp), rr.randrange(166, 196)))
    # ---------------- nuvens (o jogo pinta com a cor do céu da hora)
    nuvens = Tela(Lf, H)
    for _ in range(26):
        x0 = rr.randrange(Lf)
        y0 = rr.randrange(24, HZ - 40)
        larg = rr.randrange(30, 80)
        for k in range(rr.randrange(4, 8)):
            cx = x0 + rr.uniform(0, larg)
            cy = y0 + rr.uniform(-3, 3)
            rx = rr.uniform(6, 14)
            ry = rx * 0.5
            for yy in range(int(cy - ry), int(cy + ry) + 1):
                for xx in range(int(cx - rx), int(cx + rx) + 1):
                    u, v = (xx + 0.5 - cx) / rx, (yy + 0.5 - cy) / ry
                    if u * u + v * v <= 1:
                        # branco em cima, sombra embaixo
                        nuvens.put(xx % Lf, yy, C('#ffffff') if v < 0.25 else C('#c8d0e0'))
    return [
        ('nuvens', nuvens, []),
        ('longe', longe, luz_longe),
        ('meio', meio, luz_meio),
        ('perto', perto, luz_perto),
    ]


# ======================================================== gravação
#   "TOR1", n_pal u16, n_pal x u32 (0 = transparente)
#   n_pecas u16; cada: nome, w u16, h u16, pe i16, rle_len u32, rle
#   n_salas u8; cada: nome, w u16, h u16, câmera u16, bg_len u32, bg (deflate
#     cru do RLE dos blocos de 16 únicos), bg_map u16 por bloco, solid u8 por
#     bloco, n_objs u16 (peça u16, x i16, y i16), n_pontos u16 (nome, x u16,
#     y u16), n_portas u16 (dest, chega, x, y, w, h u16)
#   a torre de fora: peça u16, pé u16, alto das sacadas (u8 n, u16 cada)
#   panorama: volta u16, vista u16, horizonte u16, n_camadas u8; cada:
#     nome, w u16, h u16, rle_len u32, rle; n_luzes u16 (tipo u8, x u16, y u16)
def rle(idx):
    out = bytearray()
    i, n = 0, len(idx)
    while i < n:
        v = idx[i]
        k = 1
        while i + k < n and idx[i + k] == v and k < 256:
            k += 1
        out.append(k - 1)
        out += struct.pack('<H', v)
        i += k
    return bytes(out)


def txt(s):
    b = s.encode()
    return struct.pack('<B', len(b)) + b


class Paleta:
    def __init__(self):
        self.pal, self.idx = [0], {}

    def cor(self, c):
        k = (int(c[0]) << 16) | (int(c[1]) << 8) | int(c[2])
        if k not in self.idx:
            self.idx[k] = len(self.pal)
            self.pal.append(k)
        return self.idx[k]

    def imagem(self, a):
        """Índices (0 = transparente) de uma imagem RGBA."""
        h, w = a.shape[:2]
        flat = a.reshape(-1, 4)
        keys = (flat[:, 0].astype(np.int64) << 16) | (flat[:, 1].astype(np.int64) << 8) | flat[:, 2]
        uniq, inv = np.unique(keys, return_inverse=True)
        lut = np.array([self.cor(((int(k) >> 16) & 255, (int(k) >> 8) & 255, int(k) & 255)) for k in uniq], np.int64)
        idx = lut[inv.reshape(-1)]
        idx[flat[:, 3] < 100] = 0
        return idx.reshape(h, w)


TIPOS_LUZ = {'janela': 0, 'casa': 1, 'farol': 2, 'fogueira': 3, 'vagalume': 4}

PECAS = {}
PECA_PE = {}


def main():
    prev = sys.argv[1] if len(sys.argv) > 1 else None
    for nome, (fn, pe) in pecas.MOVEIS.items():
        PECAS[nome] = fn()
        PECA_PE[nome] = pe
    PECAS['torre_magos'] = pecas.torre()
    PECA_PE['torre_magos'] = pecas.PE_TORRE
    salas = [andar(n) for n in range(1, 7)] + [topo()]
    cams = camadas()
    pal = Paleta()
    nomes = list(PECAS)
    corpo = bytearray()
    corpo += struct.pack('<H', len(nomes))
    for n in nomes:
        im = PECAS[n]
        idx = pal.imagem(im.a)
        dados = rle(idx.reshape(-1).tolist())
        corpo += txt(n) + struct.pack('<HHh', im.w, im.h, PECA_PE[n])
        corpo += struct.pack('<I', len(dados)) + dados
    corpo += struct.pack('<B', len(salas))
    for s in salas:
        a = s.img.a.copy()
        idx = pal.imagem(a)
        H, W = idx.shape
        rows, cols = H // T, W // T
        blocos = idx.reshape(rows, T, cols, T).transpose(0, 2, 1, 3).reshape(rows * cols, T * T)
        ub, mapa = np.unique(blocos, axis=0, return_inverse=True)
        mapa = mapa.reshape(-1)
        z = zlib.compressobj(9, zlib.DEFLATED, -15)
        bg = z.compress(rle(ub.reshape(-1).tolist())) + z.flush()
        corpo += txt(s.nome) + struct.pack('<HHH', W, H, s.camera)
        corpo += struct.pack('<I', len(bg)) + bg
        corpo += mapa.astype('<u2').tobytes()
        corpo += s.solid.astype(np.uint8).tobytes()
        corpo += struct.pack('<H', len(s.objs))
        for peca, x, y in s.objs:
            corpo += struct.pack('<Hhh', nomes.index(peca), x, y)
        corpo += struct.pack('<H', len(s.pts))
        for n, x, y in s.pts:
            corpo += txt(n) + struct.pack('<HH', int(x), int(y))
        corpo += struct.pack('<H', len(s.portas))
        for d, ar, x, y, w, h in s.portas:
            corpo += txt(d) + txt(ar) + struct.pack('<HHHH', int(x), int(y), int(w), int(h))
        print(f'{s.nome}: {W}x{H}, {len(ub)} blocos, {len(s.objs)} móveis, {len(s.portas)} portas')
    corpo += struct.pack('<HH', nomes.index('torre_magos'), pecas.PE_TORRE)
    corpo += struct.pack('<B', len(pecas.SACADAS)) + b''.join(struct.pack('<H', v) for v in pecas.SACADAS)
    corpo += struct.pack('<HHHB', VOLTA, VISTA, HORIZONTE, len(cams))
    for nome, tela, luzes in cams:
        idx = pal.imagem(tela.a)
        dados = rle(idx.reshape(-1).tolist())
        corpo += txt(nome) + struct.pack('<HH', tela.w, tela.h)
        corpo += struct.pack('<I', len(dados)) + dados
        corpo += struct.pack('<H', len(luzes))
        for tipo, x, y in luzes:
            corpo += struct.pack('<BHH', TIPOS_LUZ[tipo], int(x) % tela.w, int(y))
    out = bytearray(b'TOR1')
    out += struct.pack('<H', len(pal.pal)) + struct.pack(f'<{len(pal.pal)}I', *pal.pal)
    out += corpo
    open(SAIDA, 'wb').write(out)
    print(f'{len(pal.pal)} cores, {len(out) // 1024} KB -> {os.path.normpath(SAIDA)}')
    if prev:
        previas(salas, cams, prev)


def previas(salas, cams, pasta):
    os.makedirs(pasta, exist_ok=True)
    for s in salas:
        im = s.img.img().copy()
        for peca, x, y in s.objs:
            im.alpha_composite(PECAS[peca].img(), (max(0, x), max(0, y)))
        im.save(os.path.join(pasta, s.nome + '.png'))
    for nome, tela, _ in cams:
        tela.img().save(os.path.join(pasta, 'camada_' + nome + '.png'))
    PECAS['torre_magos'].img().save(os.path.join(pasta, 'torre_magos.png'))


if __name__ == '__main__':
    main()
