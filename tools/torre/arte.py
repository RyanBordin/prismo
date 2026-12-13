# Ajudas de desenho da torre dos sapos magos: telas RGBA em numpy, cores
# chapadas sem contorno (como o resto do jogo), sombra pelo lado direito e
# luz pela esquerda de cima.
import math
import random
import numpy as np
from PIL import Image, ImageDraw


def C(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def sh(c, k):
    """Clareia (k > 1) ou escurece (k < 1) uma cor."""
    return tuple(max(0, min(255, int(round(v * k)))) for v in c)


def mix(a, b, t):
    return tuple(int(round(x + (y - x) * t)) for x, y in zip(a, b))


class Tela:
    """Uma imagem RGBA com as primitivas que a gente usa."""

    def __init__(self, w, h, fundo=None):
        self.w, self.h = w, h
        self.a = np.zeros((h, w, 4), np.uint8)
        if fundo is not None:
            self.a[:, :, :3] = fundo
            self.a[:, :, 3] = 255

    def put(self, x, y, c, alpha=255):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h and c is not None:
            self.a[y, x, :3] = c[:3]
            self.a[y, x, 3] = alpha

    def get(self, x, y):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h and self.a[y, x, 3]:
            return tuple(int(v) for v in self.a[y, x, :3])
        return None

    def rect(self, x0, y0, x1, y1, c):
        x0, x1 = sorted((int(round(x0)), int(round(x1))))
        y0, y1 = sorted((int(round(y0)), int(round(y1))))
        x0, y0 = max(0, x0), max(0, y0)
        x1, y1 = min(self.w - 1, x1), min(self.h - 1, y1)
        if x1 >= x0 and y1 >= y0:
            self.a[y0:y1 + 1, x0:x1 + 1, :3] = c
            self.a[y0:y1 + 1, x0:x1 + 1, 3] = 255

    def ellipse(self, cx, cy, rx, ry, c):
        y0, y1 = math.floor(cy - ry), math.ceil(cy + ry)
        for y in range(y0, y1 + 1):
            dy = (y + 0.5 - cy) / max(ry, 1e-6)
            if abs(dy) > 1:
                continue
            w = rx * math.sqrt(max(0.0, 1 - dy * dy))
            for x in range(math.floor(cx - w + 0.5), math.ceil(cx + w - 0.5)):
                self.put(x, y, c)

    def poly(self, pts, c):
        im = Image.new('L', (self.w, self.h), 0)
        ImageDraw.Draw(im).polygon([(float(x), float(y)) for x, y in pts], fill=255)
        m = np.array(im) > 0
        self.a[m, :3] = c
        self.a[m, 3] = 255

    def line(self, x0, y0, x1, y1, c):
        n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
        for i in range(n + 1):
            t = i / max(n, 1)
            self.put(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, c)

    def mask(self):
        return self.a[:, :, 3] > 0

    def paste(self, other, ox, oy):
        """Cola outra tela por cima (só onde ela tem pixel)."""
        h, w = other.h, other.w
        for y in range(h):
            yy = oy + y
            if not 0 <= yy < self.h:
                continue
            for x in range(w):
                if other.a[y, x, 3]:
                    xx = ox + x
                    if 0 <= xx < self.w:
                        self.a[yy, xx] = other.a[y, x]

    def img(self):
        return Image.fromarray(self.a, 'RGBA')


def ruido(w, h, escala, seed, oitavas=2):
    """Ruído suave 0..1 (valores interpolados de uma grade aleatória)."""
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w))
    amp, tot = 1.0, 0.0
    for o in range(oitavas):
        s = max(2, int(escala / (2 ** o)))
        gw, gh = w // s + 3, h // s + 3
        g = rng.random((gh, gw))
        ys, xs = np.mgrid[0:h, 0:w] / s
        x0, y0 = xs.astype(int), ys.astype(int)
        fx, fy = xs - x0, ys - y0
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        a = g[y0, x0] * (1 - fx) + g[y0, x0 + 1] * fx
        b = g[y0 + 1, x0] * (1 - fx) + g[y0 + 1, x0 + 1] * fx
        out += (a * (1 - fy) + b * fy) * amp
        tot += amp
        amp *= 0.5
    return out / tot


def ruido_ciclico(w, h, escala, seed, oitavas=2):
    """Ruído que emenda na horizontal (para o panorama de 360 graus)."""
    r = ruido(w + escala * 2, h, escala, seed, oitavas)
    k = np.linspace(0, 1, escala * 2)[None, :]
    a = r[:, :w].copy()
    # mistura o começo com o que passou do fim
    a[:, :escala * 2] = r[:, :escala * 2] * k + r[:, w:w + escala * 2] * (1 - k)
    return a


BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0


def bayer(h, w):
    return np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]
