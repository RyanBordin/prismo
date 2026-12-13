# Gera os quadros de todos os monstros como PNGs editáveis em
# personagens/monstros/<região>/<monstro>/<animação><n>.png (48x40, pés no
# pixel 24,32, olhando pra direita) e a lista em native/src/bestiario_lista.rs.
# Os PNGs são a fonte do jogo: depois de exportar, dá pra mexer neles no
# Aseprite. Por isso, rodar de novo só cria os monstros que ainda não têm
# pasta (não apaga o que foi editado à mão): python3 exporta.py
# Para refazer um monstro a partir do código: python3 exporta.py --refaz gralha
# (ou --refaz-todos, que sobrescreve tudo).
import os, sys, unicodedata
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from rig import Canvas, FRAMES  # noqa: E402
import floresta, praia, pantano, deserto, caverna, seixo, esgoto, torre  # noqa: E402

ANIMS = ['parado', 'anda', 'prepara', 'ataque', 'dano', 'morre']
REGIOES = [('Floresta', floresta), ('Praia', praia), ('Pântano', pantano),
           ('Deserto', deserto), ('Caverna', caverna)]
RAIZ = os.path.join(AQUI, '..', '..', 'personagens', 'monstros')
# Tamanho do quadro e onde ficam os pés (igual a native/src/personagens.rs).
W, H, CHAO = 48, 40, 8


def slug(t):
    t = unicodedata.normalize('NFKD', t).encode('ascii', 'ignore').decode()
    return t.lower().replace(' ', '-').replace('_', '-')


def todos():
    t = [(reg, nome, fn) for reg, mod in REGIOES for nome, fn in mod.MONSTROS]
    # O Seixo (um em cada região com água), depois dos 20.
    t += [(reg, nome, fn) for (nome, reg, _, _), (_, fn) in zip(seixo.VARIANTES, seixo.MONSTROS)]
    # Os do esgoto de Rivera, depois dos Seixos.
    t += [('Esgoto', nome, fn) for nome, fn in esgoto.MONSTROS]
    # Os da torre dos sapos magos (pântano), depois dos do esgoto.
    t += [('Pântano', nome, fn) for nome, fn in torre.MONSTROS]
    return t


def main():
    tudo = '--refaz-todos' in sys.argv
    refaz = {sys.argv[i + 1] for i, a in enumerate(sys.argv[:-1]) if a == '--refaz'}
    lista = []
    for reg, nome, fn in todos():
        pasta = slug(reg) + '/' + slug(nome)
        lista.append((pasta, nome, reg))
        dst = os.path.join(RAIZ, *pasta.split('/'))
        if os.path.isdir(dst) and not tudo and slug(nome) not in refaz:
            continue
        os.makedirs(dst, exist_ok=True)
        for a in ANIMS:
            for i in range(FRAMES[a]):
                cv = Canvas()
                fn(cv, a, i / FRAMES[a])
                im = Image.new('RGBA', (W, H), (0, 0, 0, 0))
                for (x, y), c in cv.px.items():
                    px, py = x + W // 2, y + H - CHAO
                    assert 0 <= px < W and 0 <= py < H, (nome, a, x, y)
                    im.putpixel((px, py), tuple(c[:3]) + (255,))
                im.save(os.path.join(dst, '%s%d.png' % (a, i + 1)))
    out = []
    w = out.append
    w('// Gerado por tools/monstros/exporta.py: não editar à mão.')
    w('// A arte fica em personagens/monstros/<pasta>/<animação><n>.png.')
    w('')
    w('/// Ordem das animações e quantos quadros cada uma tem.')
    w('pub const ANIMS: [(&str, usize); %d] = [%s];' % (
        len(ANIMS), ', '.join('("%s", %d)' % (a, FRAMES[a]) for a in ANIMS)))
    w('pub const QUADROS_POR_MONSTRO: usize = %d;' % sum(FRAMES[a] for a in ANIMS))
    w('')
    w('/// Pasta (dentro de personagens/monstros), nome e região, na ordem do')
    w('/// `monstros::Kind`.')
    w('pub const INFO: [(&str, &str, &str); %d] = [' % len(lista))
    for pasta, nome, reg in lista:
        w('    ("%s", "%s", "%s"),' % (pasta, nome, reg))
    w('];')
    dst = os.path.join(AQUI, '..', '..', 'native', 'src', 'bestiario_lista.rs')
    open(dst, 'w').write('\n'.join(out) + '\n')
    print(dst, len(lista), 'monstros')


if __name__ == '__main__':
    main()
