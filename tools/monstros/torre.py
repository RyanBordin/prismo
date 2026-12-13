# Os sapos magos da torre do pântano: sapo de pé, de manto, chapéu de junco
# trançado com aba de folha de aguapé e um cajado de raiz torta com uma
# bolota de luz na ponta. Anda pela beira da lagoa (e fica nas sacadas da
# torre) e, quando o gato chega perto, ergue o cajado e solta uma bola de
# magia devagar, que a espada ou o escudo rebatem de volta.
import math
from rig import P, wave, ease, poly

M = dict(g=P('#6f9a52'), gd=P('#4d7238'), gl=P('#93bc6c'),      # pele
         y=P('#e0d27a'), yd=P('#bba854'),                          # papo
         k=P('#1a1e14'), w=P('#f4f0dc'),                           # olho
         r=P('#5c4a78'), rd=P('#40335a'), rl=P('#7a66a0'),         # manto
         h=P('#8a7a48'), hd=P('#665832'), hl=P('#aa9a62'),         # chapéu de junco
         a=P('#4f7a4a'), ad=P('#385a36'),                          # aba de aguapé
         s=P('#6a4a30'), sd=P('#4a3220'),                          # cajado
         o=P('#c8a8ff'), ol=P('#f4ecff'), od=P('#8a6ad8'))         # bolota de luz


def orbe(cv, x, y, r, t):
    """A bolota de luz do cajado (pulsa)."""
    cv.ellipse(x, y, r, r, M['o'], M['od'], M['ol'], shade=0.3, hi=0.35)
    cv.put(x - r * 0.35, y - r * 0.35, M['ol'])
    if r > 1.6:
        for i in range(4):
            a = (t + i / 4) * 2 * math.pi
            cv.put(x + math.cos(a) * (r + 1.5), y + math.sin(a) * (r + 1.5), M['ol'] if i % 2 else M['o'])


def sapo_arquimago(cv, anim, t):
    """O chefão da torre: o sapo de pé, de manto e chapéu de junco."""
    bob, lean, step, staff_up, staff_fwd, orb_r, mouth, fall = 0.0, 0.0, 0.0, 0.0, 0.0, 1.2, False, 0.0
    blink = False
    if anim == 'parado':
        bob = 0.4 * wave(t)
        orb_r = 1.2 + 0.3 * (0.5 + 0.5 * wave(t, 2))
        blink = 0.6 < t < 0.75
    elif anim == 'anda':
        # gingado de sapo de pé: sobe e desce, o cajado vai junto
        bob = abs(wave(t, 2)) * 0.9
        step = wave(t, 2)
        lean = 0.4
    elif anim == 'prepara':
        k = ease(t)
        staff_up = 4.5 * k
        lean = -0.8 * k
        orb_r = 1.2 + 1.8 * k + (0.3 if int(t * 12) % 2 else 0)
        mouth = t > 0.4
    elif anim == 'ataque':
        k = math.sin(min(1.0, t * 2.2) * math.pi / 2)
        staff_up = 4.5 * (1 - k)
        staff_fwd = 3.5 * k
        lean = -0.8 + 2.0 * k
        orb_r = 3.0 * (1 - k) + 0.6
        mouth = True
    elif anim == 'dano':
        lean, bob = -1.6, 0.6
        orb_r = 0.8
    elif anim == 'morre':
        fall = ease(min(1.0, t * 1.5))
    if fall > 0.0:
        _caido(cv, t, fall)
        return
    base = -bob * 0.5
    x0 = lean
    # Pezões de sapo (dois, um na frente do outro).
    for fx, ph, col in ((-1.5, step, M['gd']), (1.5, -step, M['g'])):
        px = x0 * 0.3 + fx + ph * 1.2
        lift = max(0.0, ph) * 0.8 if anim == 'anda' else 0.0
        cv.rect(px - 1, -lift, px + 1.5, -lift, col)
        cv.put(px + 2.0, -lift, col)
    # Manto em sino (do pescoço ao chão).
    top = -9.5 + base
    poly(cv, [(x0 - 1.8, top), (x0 + 2.4, top), (x0 * 0.6 + 4.2, -1.0 + base * 0.3),
              (x0 * 0.6 - 4.0, -1.0 + base * 0.3)], M['r'])
    poly(cv, [(x0 * 0.6 - 4.0, -2.0), (x0 * 0.6 - 4.2, -1.0), (x0 * 0.6 + 4.2, -1.0),
              (x0 * 0.6 + 4.0, -2.0)], M['rd'])
    cv.line(x0 - 1.2, top + 1, x0 * 0.6 - 3.0, -2.5, M['rd'])
    cv.line(x0 + 1.6, top + 1, x0 + 2.4, top + 4, M['rl'])
    # Faixa de cordão com duas contas.
    cv.line(x0 * 0.8 - 3.0, -5.5 + base * 0.6, x0 * 0.8 + 3.4, -5.5 + base * 0.6, M['hd'])
    cv.put(x0 * 0.8 + 3.0, -4.5 + base * 0.6, M['hl'])
    # Cabeça larga de sapo, com o papo amarelo.
    hx, hy = x0 + 1.0, -11.5 + base
    cv.ellipse(hx, hy, 4.2, 2.8, M['g'], M['gd'], M['gl'], shade=0.3)
    cv.ellipse(hx + 1.6, hy + 1.6, 2.4, 1.1, M['y'], M['yd'], shade=0.4)
    if mouth:
        cv.line(hx + 1.0, hy + 0.8, hx + 4.0, hy + 0.6, M['k'])
    else:
        cv.line(hx + 1.6, hy + 0.4, hx + 3.8, hy + 0.2, M['gd'])
    # Olhos saltados em cima da cabeça.
    for ex, col in ((hx - 1.4, M['gd']), (hx + 2.2, M['g'])):
        cv.ellipse(ex, hy - 2.6, 1.4, 1.3, col)
        if blink:
            cv.put(ex + 0.3, hy - 2.4, M['gd'])
        else:
            cv.put(ex + 0.3, hy - 2.8, M['w'])
            cv.put(ex + 0.6, hy - 2.4, M['k'])
    # Chapéu: aba de aguapé larga e cone de junco trançado, pontinha torta.
    by = hy - 3.4
    cv.ellipse(hx - 0.2, by, 5.6, 1.2, M['a'], M['ad'], shade=0.5)
    cone = [(hx - 2.8, by - 0.4), (hx + 2.6, by - 0.4), (hx + 0.6, by - 5.5), (hx - 1.6, by - 7.0)]
    poly(cv, cone, M['h'])
    for i in range(3):
        yy = by - 1.4 - i * 1.7
        cv.line(hx - 2.2 + i * 0.6, yy, hx + 1.8 - i * 0.7, yy, M['hd'])
    cv.put(hx - 2.0, by - 7.6, M['hl'])
    cv.put(hx - 2.6, by - 7.9, M['hl'])
    # Braço e cajado de raiz (na frente), com a bolota de luz.
    sx = x0 + 4.6 + staff_fwd
    sy_top = -15.0 - staff_up + base
    cv.line(sx - 0.6, -0.2, sx, sy_top + 2, M['s'])
    cv.line(sx + 0.6, sy_top + 2.5, sx - 0.4, sy_top + 0.6, M['sd'])
    cv.put(sx + 1.0, sy_top + 1.2, M['sd'])
    hand_y = -7.0 - staff_up * 0.6 + base
    cv.line(x0 + 2.0, -8.0 + base, sx - 0.4, hand_y, M['r'])
    cv.ellipse(sx, hand_y, 0.9, 0.9, M['g'])
    orbe(cv, sx + 0.2, sy_top - 0.6, orb_r, t)
    if anim == 'dano':
        cv.put(hx - 1.1, hy - 2.8, M['w'])
        cv.put(hx + 2.5, hy - 2.8, M['w'])


def _caido(cv, t, fall):
    """Morrendo: cai de costas, o chapéu rola e a bolota apaga."""
    cy = -2.0
    poly(cv, [(-5, cy - 2), (4, cy - 2.5), (5, cy + 1.5), (-5.5, cy + 1.5)], M['r'])
    cv.line(-5, cy + 1.5, 5, cy + 1.5, M['rd'])
    cv.ellipse(-6.5, cy - 0.5, 2.6, 2.2, M['g'], M['gd'])
    cv.put(-7.0, cy - 2.4, M['w'] if t < 0.5 else M['gd'])
    cv.put(-5.4, cy - 2.4, M['w'] if t < 0.5 else M['gd'])
    # pezões pro alto
    cv.line(4, cy - 1, 6, cy - 4.0 - (1 - t), M['g'])
    cv.line(3, cy - 1, 4.5, cy - 4.5 - (1 - t), M['gd'])
    # chapéu rolando pra trás
    hx = -10.0 - 4.0 * fall
    cv.ellipse(hx, -1.2, 3.0, 0.9, M['a'], M['ad'])
    poly(cv, [(hx - 1.4, -1.6), (hx + 1.4, -1.6), (hx + 0.2, -5.0)], M['h'])
    # cajado no chão e a bolota se apagando
    cv.line(-2, 0, 9, -0.5, M['s'])
    r = max(0.0, 1.4 * (1 - t))
    if r > 0.4:
        cv.ellipse(9.5, -1.0, r, r, M['od'])


# ------------------------------------------------------- o sapinho mago
# Sapo de verdade, de quatro, que anda pulando: só o chapéu de mago (cone de
# feltro com aba e uma estrelinha) e o cajadinho de graveto com a bolota de
# luz na pata da frente o diferenciam do sapo comum do pântano.
S = dict(g=P('#6f8f4a'), d=P('#4f6a35'), l=P('#8fae5e'), y=P('#d9c46a'), k=P('#1e2416'),
         p=P('#d97a7a'))
H = dict(c=P('#4f4a8a'), d=P('#38346a'), l=P('#6f6aaa'), e=P('#f0d870'))


def sapo_mago(cv, anim, t):
    z, squash, throat, staff_up, staff_fwd, orb_r, tilt = 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0
    if anim == 'parado':
        throat = 0.5 + 0.5 * wave(t, 2)
        orb_r = 1.0 + 0.3 * (0.5 + 0.5 * wave(t, 2))
    elif anim == 'anda':
        # pulinho de sapo (o chapéu fica um pouco pra trás no ar)
        if t < 0.2:
            squash = t / 0.2
        elif t < 0.8:
            k = (t - 0.2) / 0.6
            z = math.sin(k * math.pi) * 6
            squash = -math.sin(k * math.pi)
            tilt = -math.sin(k * math.pi) * 1.2
        else:
            squash = (1 - t) / 0.2
    elif anim == 'prepara':
        k = ease(t)
        squash = k * 0.6
        throat = k * 1.2
        staff_up = 3.5 * k
        orb_r = 1.0 + 1.8 * k + (0.3 if int(t * 12) % 2 else 0)
    elif anim == 'ataque':
        k = math.sin(min(1.0, t * 2.2) * math.pi / 2)
        staff_up = 3.5 * (1 - k)
        staff_fwd = 3.0 * k
        orb_r = 2.8 * (1 - k) + 0.6
        squash = 0.3 - 0.5 * k
    elif anim == 'dano':
        squash = -0.5
        orb_r = 0.7
        tilt = 1.5
    elif anim == 'morre':
        _sapinho_morto(cv, t)
        return
    by = -3.5 - z + squash * 0.6
    # pernas de trás (dobradas; esticam no pulo)
    if squash < 0:
        cv.line(-4, by + 1, -7, by + 3 - squash * 2, S['d'])
        cv.line(-7, by + 3 - squash * 2, -8, by + 4 - squash * 2, S['d'])
    else:
        cv.ellipse(-3.5, by + 1.5, 2.5, 1.8, S['d'])
        cv.rect(-6, -z, -2, -z, S['d'])
    # corpo e papo
    cv.ellipse(0, by, 5.5 + squash * 0.5, 3.2 - squash * 0.5, S['g'], S['d'], S['l'], shade=0.25)
    cv.ellipse(2.5, by + 1.2, 2.5 + throat * 0.4, 1.4 + throat * 0.3, S['y'])
    # cajadinho de graveto na pata da frente, com a bolota de luz
    sx = 5.0 + staff_fwd
    top = by - 6.5 - staff_up
    cv.line(sx - 0.5, -z, sx, top, M['s'])
    cv.put(sx + 1, top + 1, M['sd'])
    cv.line(3, by + 2, sx - 0.5, by + 0.5 - staff_up * 0.4, S['d'])
    orbe(cv, sx + 0.3, top - 1.0, orb_r, t)
    # chapéu de mago: aba larga e cone torto com estrelinha
    hx, hy = -2.0 + tilt * 0.4, by - 3.0
    cv.ellipse(hx, hy, 4.6, 1.0, H['d'])
    cv.rect(hx - 4, hy - 0.5, hx + 4, hy - 0.5, H['c'])
    poly(cv, [(hx - 2.8, hy - 0.8), (hx + 2.6, hy - 0.8), (hx + 0.4 + tilt, hy - 5.0),
              (hx - 1.2 + tilt * 1.6, hy - 7.5)], H['c'])
    cv.line(hx + 1.6, hy - 1.2, hx + 0.6 + tilt, hy - 4.5, H['d'])
    cv.put(hx - 1.4 + tilt * 1.6, hy - 7.8, H['l'])
    cv.put(hx - 0.6, hy - 3.0, H['e'])
    # olho saltado (na frente do chapéu)
    ex, ey = 2.5, by - 3.2 + squash * 0.3
    cv.ellipse(ex, ey, 1.6, 1.4, S['g'])
    cv.put(ex + 0.5, ey - 0.5, S['k'] if anim != 'dano' else P('#f4f0dc'))


def _sapinho_morto(cv, t):
    k = ease(min(1.0, t * 1.6))
    cy = -2.5
    # de barriga pra cima, perninhas tremendo
    cv.ellipse(0, cy, 5.5, 2.6, S['y'], S['d'])
    for i, x in enumerate((-4, -2, 2, 4)):
        tw = wave(t, 3, i * 0.25) * (1 - t) * 0.8
        cv.line(x, cy - 2, x + tw, cy - 4.5, S['g'])
    # o chapéu caído do lado e o cajadinho apagado
    hx = -8 - 3 * k
    cv.ellipse(hx, -0.8, 3.2, 0.8, H['d'])
    poly(cv, [(hx - 1.6, -1.2), (hx + 1.6, -1.2), (hx - 3.0, -5.0)], H['c'])
    cv.line(5, 0, 11, -0.5, M['s'])
    r = max(0.0, 1.2 * (1 - t))
    if r > 0.4:
        cv.ellipse(11.5, -1.0, r, r, M['od'])


MONSTROS = [
    ('Sapo mago', sapo_mago),
    ('Sapo arquimago', sapo_arquimago),
]
