# Mapas de mentirinha para testar a torre num container sem o pixelartpack:
# um quarto (sala.tmx) e um pântano simples (pantano.tmx) com a lagoa grande
# no sudeste, a ilhota no meio e a passarela cruzando, nas mesmas medidas do
# pântano de verdade (tools/mundo/regioes.py). Uso: python3 mapas_teste.py pasta
import math, os, sys
import numpy as np
from PIL import Image

pasta = sys.argv[1]
os.makedirs(pasta, exist_ok=True)
T = 16
cores = [(110, 128, 84), (64, 92, 88), (40, 44, 36), (150, 120, 80)]
im = Image.new('RGB', (T * len(cores), T))
for i, c in enumerate(cores):
    im.paste(c, (i * T, 0, i * T + T, T))
im.save(os.path.join(pasta, 'teste.png'))
open(os.path.join(pasta, 'teste.tsx'), 'w').write(f'''<?xml version="1.0" encoding="UTF-8"?>
<tileset version="1.10" name="teste" tilewidth="16" tileheight="16" tilecount="{len(cores)}" columns="{len(cores)}">
 <image source="teste.png" width="{T * len(cores)}" height="16"/>
 <tile id="1"><properties><property name="agua" type="bool" value="true"/></properties></tile>
 <tile id="2"><properties><property name="solido" type="bool" value="true"/></properties></tile>
</tileset>
''')


def tmx(nome, grade, objs, cam=0):
    rows, cols = grade.shape
    csv = ',\n'.join(','.join(str(v + 1) for v in r) for r in grade)
    props = f'<properties><property name="camera" type="int" value="{cam}"/></properties>' if cam else ''
    o = '\n'.join(objs)
    open(os.path.join(pasta, nome + '.tmx'), 'w').write(f'''<?xml version="1.0" encoding="UTF-8"?>
<map version="1.10" orientation="orthogonal" renderorder="right-down" width="{cols}" height="{rows}" tilewidth="16" tileheight="16" infinite="0">
 {props}
 <tileset firstgid="1" source="teste.tsx"/>
 <layer id="1" name="chao" width="{cols}" height="{rows}"><data encoding="csv">
{csv}
</data></layer>
 <objectgroup id="2" name="pontos">
{o}
 </objectgroup>
</map>
''')


def ponto(n, x, y, i=[0]):
    i[0] += 1
    return f'  <object id="{i[0]}" name="{n}" type="ponto" x="{x}" y="{y}"><point/></object>'


g = np.zeros((11, 15), int)
g[0, :] = 2
tmx('sala', g, [ponto('entrada', 120, 120)])
# pântano 170x130
cols, rows = 170, 130
g = np.zeros((rows, cols), int)
g[0, :] = g[-1, :] = 2
g[:, 0] = g[:, -1] = 2
ys, xs = np.mgrid[0:rows, 0:cols] * T + T // 2
lagoa = ((xs - 2300) / 380) ** 2 + ((ys - 1600) / 260) ** 2 <= 1
ilhota = ((xs - 2360) / 70) ** 2 + ((ys - 1600) / 48) ** 2 <= 1
g[lagoa] = 1
g[ilhota] = 0
# passarela: do nordeste da margem, pela ilhota, até o sudoeste
for k in np.linspace(0, 1, 400):
    x = 2560 + (2060 - 2560) * k
    y = 1380 + (1840 - 1380) * k
    c, r = int(x // T), int(y // T)
    g[r - 1:r + 1, c - 1:c + 1] = 0
# mata fechando as bordas (paredes) com um caminho do topo até a lagoa
tmx('pantano', g, [ponto('de_floresta', 1360, 60), ponto('entrada', 1360, 60)], cam=288)
print('mapas em', pasta)
