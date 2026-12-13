//! A torre dos sapos magos, na ilhota da lagoa grande do pântano. Tudo vem
//! de `torre.bin` (tools/torre/gen.py, arte toda nossa):
//!
//! - a torre vista de fora: o pântano ganha aqui, na hora de carregar, a
//!   torre, a porta, os dois sapos de sentinela nas sacadas e os pontos dos
//!   sapos magos que rondam a beira da lagoa (sem mexer no pantano.tmx; um
//!   ponto `torre` no Tiled muda o lugar);
//! - os 6 andares de dentro (`torre_1` a `torre_6`), redondos, ligados por
//!   escadas: sobe pela escada da parede, desce pelo buraco do chão;
//! - o topo (`torre_topo`): uma varanda 2D que dá a volta na torre. Andando
//!   pra frente e pra trás a vista gira os 360 graus do reino, em camadas
//!   que andam mais devagar quanto mais longe (parallax). O céu, o sol, a
//!   lua, as estrelas, as janelas acesas de Rivera, o farol, a fogueira do
//!   deserto e os vagalumes do brejo seguem a hora do dia.

use crate::casa::{Bg, DoorData, ObjData, RoomData};
use std::sync::{Mutex, OnceLock};

static BIN: &[u8] = include_bytes!("torre.bin");

/// O topo (a varanda 2D com a vista).
pub const TOPO: &str = "torre_topo";
/// O andar de baixo (a porta pro pântano).
pub const TERREO: &str = "torre_1";
/// A peça da torre vista de fora (no pântano).
pub const PECA_TORRE: &str = "torre_magos";
/// Onde a torre fica no pântano se o mapa não tiver o ponto `torre`: a
/// ilhota da lagoa grande (tools/mundo/regioes.py, LAGOA + 60).
pub const LUGAR_PADRAO: (i32, i32) = (2360, 1600);
const T: i32 = 16;

pub struct Peca {
    pub nome: &'static str,
    pub w: i32,
    pub h: i32,
    pub pe: i32,
    pub px: &'static [u8],
}

/// Uma camada do panorama (uma volta inteira na largura) e as luzes que
/// acendem nela de noite.
pub struct Camada {
    pub nome: &'static str,
    pub w: i32,
    pub h: i32,
    /// Pixels (0xFF_RRGGBB, ou 0 transparente).
    pub px: Vec<u32>,
    pub luzes: Vec<(u8, i32, i32)>,
}

pub struct Dados {
    pub pal: &'static [u32],
    pub pecas: Vec<Peca>,
    pub salas: Vec<&'static RoomData>,
    pub torre: usize,
    pub pe_torre: i32,
    pub sacadas: Vec<i32>,
    /// Uma volta da varanda (pixels do chão), a largura da câmera lá e a
    /// linha do horizonte.
    pub volta: i32,
    pub vista: i32,
    pub horizonte: i32,
    pub camadas: Vec<Camada>,
}

struct Leitor {
    i: usize,
}

impl Leitor {
    fn bytes(&mut self, n: usize) -> &'static [u8] {
        let s = &BIN[self.i..self.i + n];
        self.i += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.bytes(1)[0]
    }
    fn u16(&mut self) -> u16 {
        let b = self.bytes(2);
        u16::from_le_bytes([b[0], b[1]])
    }
    fn i16(&mut self) -> i16 {
        self.u16() as i16
    }
    fn u32(&mut self) -> u32 {
        let b = self.bytes(4);
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn texto(&mut self) -> &'static str {
        let n = self.u8() as usize;
        std::str::from_utf8(self.bytes(n)).unwrap_or("")
    }
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn kind_do_pe(pe: i32) -> &'static str {
    match pe {
        -1 => "plano",
        0 => "livre",
        _ => "chao",
    }
}

/// Tudo da torre (lido uma vez).
pub fn dados() -> &'static Dados {
    static D: OnceLock<Dados> = OnceLock::new();
    D.get_or_init(|| {
        assert_eq!(&BIN[..4], b"TOR1");
        let mut r = Leitor { i: 4 };
        let n = r.u16() as usize;
        let pal: &'static [u32] = leak((0..n).map(|_| r.u32()).collect());
        let np = r.u16() as usize;
        let mut pecas = Vec::with_capacity(np);
        for _ in 0..np {
            let nome = r.texto();
            let (w, h, pe) = (r.u16() as i32, r.u16() as i32, r.i16() as i32);
            let len = r.u32() as usize;
            let px = r.bytes(len);
            pecas.push(Peca { nome, w, h, pe, px });
        }
        let ns = r.u8() as usize;
        let mut salas = Vec::with_capacity(ns);
        for _ in 0..ns {
            let name = r.texto();
            let (w, h, camera) = (r.u16() as i32, r.u16() as i32, r.u16() as i32);
            let (cols, rows) = (w / T, h / T);
            let len = r.u32() as usize;
            let bg = r.bytes(len);
            let bg_map: Vec<u16> = (0..cols * rows).map(|_| r.u16()).collect();
            let solid = r.bytes((cols * rows) as usize);
            let no = r.u16() as usize;
            let objs: Vec<ObjData> = (0..no)
                .map(|_| {
                    let (i, x, y) = (r.u16() as usize, r.i16() as i32, r.i16() as i32);
                    let p = &pecas[i];
                    ObjData {
                        name: p.nome,
                        kind: kind_do_pe(p.pe),
                        x,
                        y,
                        w: p.w,
                        h: p.h,
                        foot: p.pe.max(0),
                        px: p.px,
                    }
                })
                .collect();
            let npt = r.u16() as usize;
            let points: Vec<(&'static str, i32, i32)> = (0..npt)
                .map(|_| {
                    let n = r.texto();
                    (n, r.u16() as i32, r.u16() as i32)
                })
                .collect();
            let nd = r.u16() as usize;
            let doors: Vec<DoorData> = (0..nd)
                .map(|_| {
                    let dest = r.texto();
                    let arrive = r.texto();
                    DoorData {
                        dest,
                        arrive,
                        x: r.u16() as i32,
                        y: r.u16() as i32,
                        w: r.u16() as i32,
                        h: r.u16() as i32,
                    }
                })
                .collect();
            salas.push(&*Box::leak(Box::new(RoomData {
                name,
                w,
                h,
                tile: T,
                cols,
                rows,
                camera,
                pal,
                bg,
                bg_map: leak(bg_map),
                solid,
                objects: leak(objs),
                points: leak(points),
                doors: leak(doors),
                highs: &[],
            })));
        }
        let torre = r.u16() as usize;
        let pe_torre = r.u16() as i32;
        let nsac = r.u8() as usize;
        let sacadas = (0..nsac).map(|_| r.u16() as i32).collect();
        let (volta, vista, horizonte) = (r.u16() as i32, r.u16() as i32, r.u16() as i32);
        let nc = r.u8() as usize;
        let mut camadas = Vec::with_capacity(nc);
        for _ in 0..nc {
            let nome = r.texto();
            let (w, h) = (r.u16() as i32, r.u16() as i32);
            let len = r.u32() as usize;
            let px = crate::casa::unpack(r.bytes(len), pal, (w * h) as usize);
            let nl = r.u16() as usize;
            let luzes = (0..nl)
                .map(|_| (r.u8(), r.u16() as i32, r.u16() as i32))
                .collect();
            camadas.push(Camada {
                nome,
                w,
                h,
                px,
                luzes,
            });
        }
        Dados {
            pal,
            pecas,
            salas,
            torre,
            pe_torre,
            sacadas,
            volta,
            vista,
            horizonte,
            camadas,
        }
    })
}

/// É um mapa da torre (os andares e o topo)?
pub fn e_da_torre(nome: &str) -> bool {
    nome.starts_with("torre_")
}

/// O mapa `nome` da torre.
pub fn sala(nome: &str) -> Option<&'static RoomData> {
    dados().salas.iter().copied().find(|s| s.name == nome)
}

/// Os nomes dos mapas da torre, de baixo pra cima.
pub fn nomes() -> Vec<&'static str> {
    dados().salas.iter().map(|s| s.name).collect()
}

// --- A torre no pântano ------------------------------------------------

/// Onde ficou a torre no pântano: o meio da base (os pés da porta).
pub fn lugar(pantano: &RoomData) -> (i32, i32) {
    escolhe_lugar(pantano)
}

fn tile_de(d: &RoomData, c: i32, r: i32) -> u8 {
    if c < 0 || r < 0 || c >= d.cols || r >= d.rows {
        return 1;
    }
    d.solid.get((r * d.cols + c) as usize).copied().unwrap_or(1)
}

/// Quantos quadradinhos de chão dá pra alcançar andando a partir de (c, r),
/// sem passar pelos travados em `fora`. Devolve também a marca de quem foi
/// alcançado.
fn alcance(d: &RoomData, c0: i32, r0: i32, fora: &dyn Fn(i32, i32) -> bool) -> (usize, Vec<bool>) {
    let (cols, rows) = (d.cols, d.rows);
    let mut seen = vec![false; (cols * rows) as usize];
    if tile_de(d, c0, r0) != 0 || fora(c0, r0) {
        return (0, seen);
    }
    let mut fila = std::collections::VecDeque::new();
    seen[(r0 * cols + c0) as usize] = true;
    fila.push_back((c0, r0));
    let mut n = 0;
    while let Some((c, r)) = fila.pop_front() {
        n += 1;
        for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nc, nr) = (c + dc, r + dr);
            if nc < 0 || nr < 0 || nc >= cols || nr >= rows {
                continue;
            }
            let i = (nr * cols + nc) as usize;
            if seen[i] || tile_de(d, nc, nr) != 0 || fora(nc, nr) {
                continue;
            }
            seen[i] = true;
            fila.push_back((nc, nr));
        }
    }
    (n, seen)
}

/// De onde o gato chega no pântano (para ver o que dá pra alcançar).
fn chegada(d: &RoomData) -> (i32, i32) {
    let p = d
        .points
        .iter()
        .find(|p| p.0 == "de_floresta")
        .or_else(|| d.points.iter().find(|p| p.0 == "entrada"))
        .map(|p| (p.1, p.2))
        .unwrap_or((d.w / 2, 40));
    // o chão livre mais perto
    let (c0, r0) = (p.0 / d.tile, p.1 / d.tile);
    for raio in 0..12 {
        for dr in -raio..=raio {
            for dc in -raio..=raio {
                if tile_de(d, c0 + dc, r0 + dr) == 0 {
                    return (c0 + dc, r0 + dr);
                }
            }
        }
    }
    (c0, r0)
}

/// O pé da torre (em quadradinhos) com a base em (ax, ay).
fn pe_tiles(ax: i32, ay: i32) -> (i32, i32, i32, i32) {
    let dd = dados();
    let p = &dd.pecas[dd.torre];
    let (x0, x1) = (ax - p.w / 2 + 6, ax + p.w / 2 - 6);
    let (y0, y1) = (ay - dd.pe_torre + 8, ay + 3);
    (x0 / T, y0 / T, x1 / T, y1 / T)
}

/// Escolhe o lugar da torre: o ponto `torre` do mapa, se tiver; senão, o
/// mais perto da ilhota da lagoa onde a base fica em terra (ou quase), a
/// porta e a frente dela são chão, e a torre não corta caminho nenhum
/// (o que dava pra alcançar continua dando).
fn escolhe_lugar(d: &RoomData) -> (i32, i32) {
    if let Some(p) = d.points.iter().find(|p| p.0 == "torre") {
        return (p.1, p.2);
    }
    let (c0, r0) = chegada(d);
    let (antes, _) = alcance(d, c0, r0, &|_, _| false);
    let (px, py) = LUGAR_PADRAO;
    let mut cands: Vec<(i32, i32, i32)> = Vec::new();
    let passo = 8;
    for dy in (-520..=520).step_by(passo) {
        for dx in (-560..=560).step_by(passo) {
            let (ax, ay) = (px + dx, py + dy);
            let (tc0, tr0, tc1, tr1) = pe_tiles(ax, ay);
            if tc0 < 1 || tr0 < 1 || tc1 >= d.cols - 1 || tr1 + 3 >= d.rows - 1 {
                continue;
            }
            // base em terra ou na beira (no máximo um terço na água)
            let mut terra = 0;
            let mut total = 0;
            let mut parede = false;
            for r in tr0..=tr1 {
                for c in tc0..=tc1 {
                    total += 1;
                    match tile_de(d, c, r) {
                        0 => terra += 1,
                        1 => parede = true,
                        _ => {}
                    }
                }
            }
            if parede || terra * 3 < total * 2 {
                continue;
            }
            // a frente da porta: chão
            let frente = ((ax - 14) / T..=(ax + 14) / T)
                .all(|c| ((ay + 6) / T..=(ay + 34) / T).all(|r| tile_de(d, c, r) == 0));
            if !frente {
                continue;
            }
            cands.push((dx * dx + dy * dy, ax, ay));
        }
    }
    cands.sort();
    for &(_, ax, ay) in cands.iter().take(400) {
        let (tc0, tr0, tc1, tr1) = pe_tiles(ax, ay);
        let fora = |c: i32, r: i32| c >= tc0 && c <= tc1 && r >= tr0 && r <= tr1;
        let (depois, seen) = alcance(d, c0, r0, &fora);
        let (fc, fr) = (ax / T, (ay + 24) / T);
        let pe_n = ((tc1 - tc0 + 1) * (tr1 - tr0 + 1)) as usize;
        if seen[(fr * d.cols + fc) as usize] && depois + pe_n + 4 >= antes {
            return (ax, ay);
        }
    }
    LUGAR_PADRAO
}

/// Pontos de terra na beira da lagoa em volta da torre, onde os sapos
/// magos rondam: chão com água a até 2 quadradinhos, longe da porta e um
/// do outro, que dá pra alcançar andando.
fn rondas(d: &RoomData, ax: i32, ay: i32, seen: &[bool]) -> Vec<(i32, i32)> {
    let mut beira = Vec::new();
    for r in 1..d.rows - 1 {
        for c in 1..d.cols - 1 {
            if tile_de(d, c, r) != 0 || !seen[(r * d.cols + c) as usize] {
                continue;
            }
            let agua = (-2..=2).any(|dr| (-2..=2).any(|dc| tile_de(d, c + dc, r + dr) == 2));
            let (x, y) = (c * T + T / 2, r * T + T / 2);
            let dist = ((x - ax) as f64).hypot((y - ay) as f64);
            if agua && (110.0..600.0).contains(&dist) {
                beira.push((x, y));
            }
        }
    }
    // espalhados: um de cada vez, o mais longe dos que já foram
    let mut escolhidos: Vec<(i32, i32)> = Vec::new();
    let longe: Vec<(i32, i32)> = d
        .points
        .iter()
        .filter(|p| !p.0.starts_with("m_") && !p.0.starts_with("luz_"))
        .map(|p| (p.1, p.2))
        .chain(d.doors.iter().map(|o| (o.x + o.w / 2, o.y + o.h / 2)))
        .collect();
    beira.retain(|&(x, y)| longe.iter().all(|&(px, py)| ((px - x) as f64).hypot((py - y) as f64) > 140.0));
    let mut semente = 1u64;
    while escolhidos.len() < 7 && !beira.is_empty() {
        let melhor = if escolhidos.is_empty() {
            semente = semente.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            // o primeiro: o mais perto da torre (ronda a ilhota)
            *beira
                .iter()
                .min_by_key(|&&(x, y)| (x - ax).pow(2) + (y - ay).pow(2))
                .unwrap()
        } else {
            *beira
                .iter()
                .max_by_key(|&&(x, y)| {
                    escolhidos
                        .iter()
                        .map(|&(ex, ey)| (ex - x).pow(2) + (ey - y).pow(2))
                        .min()
                        .unwrap_or(0)
                })
                .unwrap()
        };
        let perto = escolhidos
            .iter()
            .map(|&(ex, ey)| ((ex - melhor.0) as f64).hypot((ey - melhor.1) as f64))
            .fold(f64::MAX, f64::min);
        if perto < 90.0 {
            break;
        }
        escolhidos.push(melhor);
    }
    escolhidos
}

/// O pântano com a torre: a torre na ilhota, a porta que entra no térreo,
/// o ponto `de_torre` onde o gato sai, os sapos de sentinela nas sacadas
/// (`sentinela_mago_<altura>`) e os que rondam a beira (`m_sapo_mago`).
/// Tira do caminho as moitas e árvores soltas que ficariam dentro da torre.
/// Guarda o resultado (o mapa pode ser lido de novo no exe de teste).
pub fn com_torre(pantano: &'static RoomData) -> &'static RoomData {
    static FEITOS: Mutex<Vec<(usize, &'static RoomData)>> = Mutex::new(Vec::new());
    let chave = pantano as *const RoomData as usize;
    let mut feitos = FEITOS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&(_, d)) = feitos.iter().find(|(k, _)| *k == chave) {
        return d;
    }
    let dd = dados();
    let (ax, ay) = escolhe_lugar(pantano);
    let p = &dd.pecas[dd.torre];
    // As cores da torre entram no fim da paleta do pântano.
    let mut pal = pantano.pal.to_vec();
    let mut novas: Vec<(u16, u16)> = Vec::new();
    let mut px = Vec::with_capacity(p.px.len());
    for t in p.px.chunks_exact(3) {
        let i = u16::from_le_bytes([t[1], t[2]]);
        let j = if i == 0 {
            0
        } else if let Some(&(_, j)) = novas.iter().find(|(a, _)| *a == i) {
            j
        } else {
            let j = pal.len() as u16;
            pal.push(dd.pal[i as usize]);
            novas.push((i, j));
            j
        };
        px.push(t[0]);
        px.extend_from_slice(&j.to_le_bytes());
    }
    // A arte tem 4 px de degrau abaixo da base.
    let (x0, y0) = (ax - p.w / 2, ay - (p.h - 4));
    let dentro = |o: &ObjData| {
        let (bx, by) = (o.x + o.w / 2, o.y + o.h);
        bx > x0 - 6 && bx < x0 + p.w + 6 && by > y0 + 40 && by < ay + 40
    };
    let mut objs: Vec<ObjData> = pantano.objects.iter().copied().filter(|o| !dentro(o)).collect();
    objs.push(ObjData {
        name: PECA_TORRE,
        kind: "chao",
        x: x0,
        y: y0,
        w: p.w,
        h: p.h,
        foot: dd.pe_torre,
        px: leak(px),
    });
    let mut doors = pantano.doors.to_vec();
    doors.push(DoorData {
        dest: TERREO,
        arrive: "de_pantano",
        x: ax - 12,
        y: ay + 4,
        w: 24,
        h: 8,
    });
    let mut points: Vec<(&'static str, i32, i32)> = pantano.points.to_vec();
    points.retain(|p| p.0 != "de_torre");
    points.push(("de_torre", ax, ay + 30));
    // Sentinelas: um em cada sacada, de lados trocados.
    for (k, &alto) in dd.sacadas.iter().enumerate() {
        let lado = if k % 2 == 0 { -1 } else { 1 };
        let (sx, sy) = (ax + lado * 19, ay + 5);
        let nome: &'static str =
            Box::leak(format!("sentinela_mago_{}", alto + (sy - ay)).into_boxed_str());
        points.push((nome, sx, sy));
    }
    // Os que rondam a beira da lagoa.
    let (c0, r0) = chegada(pantano);
    let (tc0, tr0, tc1, tr1) = pe_tiles(ax, ay);
    let fora = |c: i32, r: i32| c >= tc0 && c <= tc1 && r >= tr0 && r <= tr1;
    let (_, seen) = alcance(pantano, c0, r0, &fora);
    for (x, y) in rondas(pantano, ax, ay, &seen) {
        points.push(("m_sapo_mago", x, y));
    }
    let nova = Box::leak(Box::new(RoomData {
        name: pantano.name,
        w: pantano.w,
        h: pantano.h,
        tile: pantano.tile,
        cols: pantano.cols,
        rows: pantano.rows,
        camera: pantano.camera,
        pal: leak(pal),
        bg: pantano.bg,
        bg_map: pantano.bg_map,
        solid: pantano.solid,
        objects: leak(objs),
        points: leak(points),
        doors: leak(doors),
        highs: pantano.highs,
    }));
    feitos.push((chave, nova));
    nova
}

// --- A varanda do topo -------------------------------------------------

/// Na varanda o gato dá a volta: passando de uma ponta, aparece na outra
/// (o chão e a vista emendam sem costura). Devolve quanto andou (para a
/// câmera ir junto), ou 0.
pub fn da_a_volta(x: f64) -> f64 {
    let dd = dados();
    let (volta, meia) = (dd.volta as f64, dd.vista as f64 / 2.0);
    if x >= volta + meia {
        -volta
    } else if x < meia {
        volta
    } else {
        0.0
    }
}

/// A vista atrás da mureta, já pronta para a câmera: a cor de cada pixel
/// e o que ele é (0 terra, que pega o tom da hora; 1 céu, que já vem da
/// cor da hora; 2 luz, que brilha sem tom).
pub struct Vista {
    pub px: Vec<u32>,
    pub cls: Vec<u8>,
    pub tom: Option<[f64; 3]>,
}

fn rgb(c: u32) -> [f64; 3] {
    [
        ((c >> 16) & 255) as f64,
        ((c >> 8) & 255) as f64,
        (c & 255) as f64,
    ]
}

fn hex(c: [f64; 3]) -> u32 {
    let q = |v: f64| v.round().clamp(0.0, 255.0) as u32;
    (q(c[0]) << 16) | (q(c[1]) << 8) | q(c[2])
}

fn mistura(a: u32, b: u32, t: f64) -> u32 {
    let (a, b) = (rgb(a), rgb(b));
    let t = t.clamp(0.0, 1.0);
    hex([
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ])
}

/// O céu em cada hora: (hora, cor de cima, cor do horizonte).
const CEU: [(f64, u32, u32); 9] = [
    (0.0, 0x0b0f2a, 0x283262),
    (5.9, 0x0b0f2a, 0x283262),
    (6.45, 0x3d4c8a, 0xf0b49a),
    (7.0, 0x5d9fd6, 0xcfe8f2),
    (16.9, 0x5d9fd6, 0xcfe8f2),
    (17.5, 0x4a5c9e, 0xf3a35e),
    (18.0, 0x2c2f66, 0xb0607a),
    (18.6, 0x0b0f2a, 0x283262),
    (24.0, 0x0b0f2a, 0x283262),
];

/// As cores do céu (de cima e do horizonte) na hora `h`.
pub fn ceu(h: f64) -> (u32, u32) {
    let h = h.rem_euclid(24.0);
    for w in CEU.windows(2) {
        let (a, b) = (w[0], w[1]);
        if h >= a.0 && h <= b.0 {
            let t = (h - a.0) / (b.0 - a.0).max(1e-6);
            return (mistura(a.1, b.1, t), mistura(a.2, b.2, t));
        }
    }
    (CEU[0].1, CEU[0].2)
}

/// Onde está o sol (ou a lua): direção em graus (0 norte, 90 leste) e
/// altura (0 no horizonte, 1 lá em cima). No Brasil o sol do meio-dia fica
/// pro norte.
pub fn astro(h: f64, lua: bool) -> (f64, f64) {
    let base = if lua { 18.0 } else { 6.0 };
    let k = (h - base).rem_euclid(24.0) / 12.0;
    let az = (90.0 - k * 180.0).rem_euclid(360.0);
    (az, (k * std::f64::consts::PI).sin())
}

fn hash(a: i32, b: i32) -> u32 {
    let mut x = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x
}

const BAYER: [[f64; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// Monta a vista para a câmera `cam_x` (a esquerda da câmera no chão da
/// varanda), no retângulo `view`, na hora `hora`; `relogio` faz piscar as
/// estrelas, o farol e os vagalumes. Só os pixels onde o fundo da varanda
/// é transparente importam (`bg`).
pub fn vista(bg: &Bg, cam_x: f64, view: (i32, i32, i32, i32), hora: f64, relogio: f64) -> Vista {
    let dd = dados();
    let (vx, vy, w, h) = view;
    let n = (w * h) as usize;
    let mut px = vec![0u32; n];
    let mut cls = vec![0u8; n];
    let (topo, hz) = ceu(hora);
    let escuro = crate::tempo::escuridao(hora);
    let tom = crate::tempo::tom(hora);
    let volta = dd.volta as f64;
    let meia = w as f64 / 2.0;
    let centro = cam_x + meia;
    let hzy = dd.horizonte;
    // a coluna da camada (largura L, fator L/volta) que aparece em x
    let coluna = |l: i32, x: i32| -> i32 {
        let f = l as f64 / volta;
        ((centro * f + (x as f64 - meia)).floor() as i32).rem_euclid(l)
    };
    let camada = |nome: &str| dd.camadas.iter().find(|c| c.nome == nome);
    let longe = camada("longe").unwrap_or(&dd.camadas[0]);
    // 1) O céu (degradê em degraus pontilhados) e as estrelas.
    for y in 0..h {
        let wy = vy + y;
        let k = (wy as f64 / hzy as f64).clamp(0.0, 1.0).powf(1.5);
        for x in 0..w {
            let i = (y * w + x) as usize;
            if bg.at(vx + x, wy) != 0 {
                continue;
            }
            let b = (BAYER[(wy & 3) as usize][((vx + x) & 3) as usize] + 0.5) / 16.0;
            let q = ((k * 10.0 + b - 0.5).round() / 10.0).clamp(0.0, 1.0);
            px[i] = mistura(topo, hz, q);
            cls[i] = 1;
            if escuro > 0.05 && wy < hzy - 6 {
                let c = coluna(longe.w, x);
                let s = hash(c, wy);
                if s % 997 < 5 {
                    let pisca = 0.55 + 0.45 * (relogio * (1.5 + (s % 7) as f64 * 0.4) + (s % 100) as f64).sin();
                    let forte = if s % 5 == 0 { 1.0 } else { 0.6 };
                    px[i] = mistura(px[i], 0xfff8e0, escuro * pisca * forte);
                    cls[i] = 2;
                }
            }
        }
    }
    // 2) O sol e a lua (atrás das terras).
    let disco = |px: &mut Vec<u32>, cls: &mut Vec<u8>, az: f64, alt: f64, r: f64, cor: u32, halo: u32, c: u8| {
        if alt < -0.08 {
            return;
        }
        let lc = az / 360.0 * longe.w as f64;
        let f = longe.w as f64 / volta;
        let mut sx = lc - centro * f + meia;
        let l = longe.w as f64;
        sx = (sx - meia).rem_euclid(l) + meia;
        if sx > l / 2.0 + meia {
            sx -= l;
        }
        let sy = hzy as f64 - 6.0 - alt * (hzy as f64 - 30.0) - vy as f64;
        for y in (sy - r * 2.2) as i32..=(sy + r * 2.2) as i32 {
            for x in (sx - r * 2.2) as i32..=(sx + r * 2.2) as i32 {
                if x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let i = (y * w + x) as usize;
                if cls[i] == 0 {
                    continue;
                }
                let d = ((x as f64 + 0.5 - sx).powi(2) + (y as f64 + 0.5 - sy).powi(2)).sqrt();
                if d <= r {
                    px[i] = cor;
                    cls[i] = c;
                } else if d <= r * 2.2 {
                    let b = (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0;
                    if (1.0 - (d - r) / (r * 1.2)) * 0.6 > b {
                        px[i] = mistura(px[i], halo, 0.35);
                    }
                }
            }
        }
    };
    let (saz, salt) = astro(hora, false);
    let cor_sol = mistura(0xfff6d0, 0xff9a4a, 1.0 - (salt * 2.5).min(1.0));
    disco(&mut px, &mut cls, saz, salt, 6.0, cor_sol, cor_sol, 1);
    let (laz, lalt) = astro(hora, true);
    if escuro > 0.1 {
        disco(&mut px, &mut cls, laz, lalt, 5.0, 0xeef0f8, 0x8890c0, 2);
    }
    // As nuvens passam devagar, com a cor do céu da hora (brancas de dia,
    // rosadas no fim da tarde, cinza-azuladas de noite).
    if let Some(nv) = camada("nuvens") {
        let anda = (relogio * 1.5) as i32;
        for y in 0..h {
            let wy = vy + y;
            if wy < 0 || wy >= nv.h {
                continue;
            }
            for x in 0..w {
                let i = (y * w + x) as usize;
                if cls[i] == 0 || bg.at(vx + x, wy) != 0 {
                    continue;
                }
                let p = nv.px[(wy * nv.w + (coluna(nv.w, x) + anda).rem_euclid(nv.w)) as usize];
                if p == 0 {
                    continue;
                }
                let c = mistura(p & 0xff_ffff, hz, 0.3);
                let c = mistura(c, topo, escuro * 0.7);
                px[i] = mistura(px[i], c, 0.85);
                cls[i] = 1;
            }
        }
    }
    // 3) As camadas, da mais longe pra mais perto. As de longe pegam um
    // pouco da cor do horizonte (a bruma).
    for cam in dd.camadas.iter().filter(|c| c.nome != "nuvens") {
        let bruma = match cam.nome {
            "longe" => 0.3,
            "meio" => 0.12,
            _ => 0.0,
        };
        for y in 0..h {
            let wy = vy + y;
            if wy < 0 || wy >= cam.h {
                continue;
            }
            for x in 0..w {
                let i = (y * w + x) as usize;
                if bg.at(vx + x, wy) != 0 {
                    continue;
                }
                let p = cam.px[(wy * cam.w + coluna(cam.w, x)) as usize];
                if p == 0 {
                    continue;
                }
                px[i] = if bruma > 0.0 { mistura(p & 0xff_ffff, hz, bruma) } else { p & 0xff_ffff };
                cls[i] = 0;
            }
        }
    }
    // 4) As luzes da noite: janelas de Rivera e da casa, o farol, a
    // fogueira do acampamento e os vagalumes do brejo.
    if escuro > 0.25 {
        let forca = ((escuro - 0.25) / 0.5).min(1.0);
        for cam in &dd.camadas {
            for &(tipo, lx, ly) in &cam.luzes {
                let f = cam.w as f64 / volta;
                let mut sx = (lx as f64 - centro * f + meia - meia).rem_euclid(cam.w as f64) + meia;
                if sx > cam.w as f64 / 2.0 + meia {
                    sx -= cam.w as f64;
                }
                let s = hash(lx, ly);
                let mut pts: Vec<(i32, i32, u32, f64)> = Vec::new();
                match tipo {
                    // janela: umas acesas, outras não
                    0 => {
                        if s % 3 != 0 {
                            pts.push((0, 0, 0xffd27a, 1.0));
                        }
                    }
                    1 => pts.push((0, 0, 0xffe08a, 1.0)),
                    2 => {
                        // farol: a luz e o facho que gira
                        pts.push((0, 0, 0xfffbe0, 1.0));
                        let lado = if (relogio * 0.8).sin() > 0.0 { 1 } else { -1 };
                        for k in 1..14 {
                            pts.push((lado * k, 0, 0xfff0b0, 0.7 - k as f64 * 0.045));
                        }
                    }
                    3 => {
                        let fl = (relogio * 9.0 + lx as f64).sin() * 0.5 + 0.5;
                        pts.push((0, 0, 0xffb040, 1.0));
                        pts.push((1, 0, 0xff8a30, 0.9));
                        pts.push((0, -1, 0xffe080, fl));
                    }
                    _ => {
                        // vagalume: passeia e pisca
                        let t = relogio * 0.7 + (s % 100) as f64;
                        let a = ((relogio * (2.0 + (s % 5) as f64 * 0.5) + s as f64).sin() * 0.5 + 0.5).powi(3);
                        if a > 0.15 {
                            let (ox, oy) = ((t.sin() * 6.0).round() as i32, ((t * 1.3).cos() * 3.0).round() as i32);
                            pts.push((ox, oy, 0xd8ff7a, a));
                        }
                    }
                }
                for (ox, oy, c, a) in pts {
                    let x = sx.floor() as i32 + ox;
                    let y = ly + oy - vy;
                    if x < 0 || y < 0 || x >= w || y >= h {
                        continue;
                    }
                    if bg.at(vx + x, vy + y) != 0 {
                        continue;
                    }
                    let i = (y * w + x) as usize;
                    px[i] = mistura(px[i], c, a * forca);
                    cls[i] = 2;
                }
            }
        }
    }
    Vista { px, cls, tom }
}

/// Depois de desenhar a varanda com a vista atrás: o que é terra, chão,
/// gato e móveis pega o tom da hora (como no resto do mundo); o céu e as
/// luzes ficam como vieram.
pub fn tinge(v: &Vista, out: &mut [u32]) {
    let Some(t) = v.tom else {
        return;
    };
    for (i, o) in out.iter_mut().enumerate() {
        if v.cls.get(i).copied().unwrap_or(0) > 0 && *o == v.px[i] {
            continue;
        }
        let c = rgb(*o);
        *o = hex([c[0] * t[0], c[1] * t[1], c[2] * t[2]]);
    }
}
