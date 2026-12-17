// A quest do BMO em Rivera (parte 3): a fonte da praça com as carpinhas,
// o BMO rondando a fonte de noite, o pessoal do cais e da praça com nome,
// casa e rotina, e as falas humanas em ▒▒▒ com as palavras que o gato já
// entende.
//
// Os pontos da quest entram no mapa da cidade na hora de carregar (como as
// entradas do esgoto), sem mexer no gerador de Rivera. Ponto com `@dia` ou
// `@noite` no fim só aparece nesse período (veja `Povo::do_mapa`).

use crate::casa::{Obj, ObjData, Room, RoomData};
use crate::quest::Quest;
use std::sync::Mutex;

/// O meio da fonte da praça (o tanque em cruz, com as carpinhas).
pub const FONTE: &str = "fonte_carpas";

/// Quem é quem na quest: id do ponto, nome, casa (objeto do mapa de
/// Rivera; o interior vem depois) e o que faz de dia e de noite.
pub struct Morador {
    pub id: &'static str,
    pub nome: &'static str,
    pub casa: &'static str,
    pub dia: &'static str,
    pub noite: &'static str,
}

/// A casa do Guarda Marco é a mais perto da prefeitura (`casa_do_marco`).
pub const CASA_DO_MARCO: &str = "(a casa mais perto da prefeitura)";

pub const MORADORES: [Morador; 6] = [
    Morador {
        id: "npc_ben",
        nome: "Ben",
        casa: "casa_cais_355",
        dia: "pesca no cais ao lado da Lou",
        noite: "em casa, lendo o jornal alto para a Nina",
    },
    Morador {
        id: "npc_nina",
        nome: "Nina",
        casa: "casa_cais_355",
        dia: "brinca no cais perto do avô",
        noite: "dorme",
    },
    Morador {
        id: "npc_lou",
        nome: "Lou",
        casa: "casa_cais_356",
        dia: "pesca no cais e briga com o Ben",
        noite: "conserta redes na varanda, acordada",
    },
    Morador {
        id: "npc_otto",
        nome: "Otto",
        casa: "casa_cais_359",
        dia: "na porta da oficina de varas",
        noite: "dorme (fecha às 18h)",
    },
    Morador {
        id: "npc_marco",
        nome: "Guarda Marco",
        casa: CASA_DO_MARCO,
        dia: "ronda a fonte da praça",
        noite: "em casa",
    },
    Morador {
        id: "gato_de_rua1",
        nome: "BMO",
        casa: "(Baixada, com o bando)",
        dia: "na Baixada com o bando",
        noite: "ronda a fonte da praça",
    },
];

/// Onde a vara velha do Otto fica encostada de noite (do lado da oficina).
pub const VARA: &str = "vara_otto";

/// O capacho da oficina, onde o Rufus dorme.
pub const RUFUS: &str = "rufus";

/// Os pescadores do cais viram o Ben e a Lou.
const PESCADORES: [&str; 2] = ["npc_pescador1", "npc_pescador2"];

/// O tanque da fonte: o objeto `piscina` do mapa.
fn tanque(city: &RoomData) -> Option<&ObjData> {
    city.objects.iter().find(|o| o.name == "piscina")
}

/// A frente da casa (o meio, um pouco abaixo da parede).
fn porta(o: &ObjData) -> (i32, i32) {
    (o.x + o.w / 2, o.y + o.h + 8)
}

/// A casa do Guarda Marco: a casa mais perto da prefeitura.
pub fn casa_do_marco(city: &RoomData) -> Option<&'static str> {
    let pref = city.objects.iter().find(|o| o.name == "prefeitura")?;
    let (px, py) = (pref.x + pref.w / 2, pref.y + pref.h);
    city.objects
        .iter()
        .filter(|o| o.name.starts_with("casa_"))
        .min_by_key(|o| {
            let (x, y) = porta(o);
            (x - px).pow(2) + (y - py).pow(2)
        })
        .map(|o| o.name)
}

/// Os pontos que a quest põe na cidade.
pub fn pontos_da_quest(city: &RoomData) -> Vec<(&'static str, i32, i32)> {
    let obj = |n: &str| city.objects.iter().find(|o| o.name == n);
    let ponto = |n: &str| {
        city.points
            .iter()
            .find(|p| p.0 == n)
            .map(|p| (p.1, p.2))
    };
    let mut v = Vec::new();
    if let Some(f) = tanque(city) {
        let (cx, cy) = (f.x + f.w / 2, f.y + f.h / 2);
        v.push((FONTE, cx, cy));
        // O guarda ronda a fonte de dia; o BMO, de noite, fica na beira.
        v.push(("npc_marco@dia", cx, f.y + f.h + 14));
        v.push(("gato_de_rua1@noite", f.x - 8, cy + 10));
    }
    if let Some((x, y)) = PESCADORES.iter().find_map(|p| ponto(p)) {
        v.push(("npc_ben@dia", x, y));
        v.push(("npc_lou@dia", x - 26, y + 4));
        v.push(("npc_nina@dia", x - 14, y + 24));
    }
    if let Some(o) = obj("casa_cais_356") {
        let (x, y) = porta(o);
        v.push(("npc_lou@noite", x + 16, y));
    }
    if let Some(o) = obj("casa_cais_359") {
        v.push(("npc_otto@dia", porta(o).0, porta(o).1));
        let (jx, jy) = janela(o);
        v.push((VARA, jx, jy));
        v.push((RUFUS, porta(o).0 - 14, o.y + o.h + 4));
    }
    v
}

/// A janela do lado da oficina do Otto, onde a vara fica de noite.
fn janela(o: &ObjData) -> (i32, i32) {
    (o.x + o.w + 6, o.y + o.h - 4)
}

/// Moitas em volta da oficina do Otto: um caminho escondido do mato até
/// a janela da vara (cópias de uma moita que já existe na cidade).
pub fn moitas_da_oficina(city: &RoomData) -> Vec<ObjData> {
    let Some(o) = city.objects.iter().find(|o| o.name == "casa_cais_359") else {
        return Vec::new();
    };
    let Some(m) = city
        .objects
        .iter()
        .filter(|m| crate::casa::esconde(m.name) && m.h >= 14 && m.w <= 40)
        .min_by_key(|m| (!m.name.starts_with("arbusto"), m.w))
    else {
        return Vec::new();
    };
    let (jx, jy) = janela(o);
    // Da janela para o lado de fora, em zigue-zague, uma a cada ~22 px.
    [(10, 8), (30, -4), (50, 10), (70, -2), (16, -22), (90, 8)]
        .iter()
        .map(|&(dx, dy)| ObjData {
            x: jx + dx - m.w / 2,
            y: jy + dy - m.h + 4,
            ..*m
        })
        .collect()
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

/// Rivera com o pessoal da quest. Guarda o resultado (o mapa da cidade
/// pode ser lido de novo no exe de teste).
pub fn com_quest(city: &'static RoomData) -> &'static RoomData {
    static FEITOS: Mutex<Vec<(usize, &'static RoomData)>> = Mutex::new(Vec::new());
    let chave = city as *const RoomData as usize;
    let mut feitos = FEITOS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&(_, d)) = feitos.iter().find(|(k, _)| *k == chave) {
        return d;
    }
    let novos = pontos_da_quest(city);
    let mut points: Vec<(&'static str, i32, i32)> = city
        .points
        .iter()
        .filter(|p| novos.is_empty() || !PESCADORES.contains(&p.0))
        .copied()
        .collect();
    points.extend(novos);
    let mut objects = city.objects.to_vec();
    objects.extend(moitas_da_oficina(city));
    let nova: &'static RoomData = Box::leak(Box::new(RoomData {
        points: leak(points),
        objects: leak(objects),
        ..*city
    }));
    feitos.push((chave, nova));
    nova
}

// --- Falas -----------------------------------------------------------------

/// Palavras que o gato entende desde o começo.
const SABE: [&str; 6] = ["peixe", "peixes", "gato", "gatos", "gatinho", "carpa"];

/// Palavras que entram no dicionário depois de ouvir a briga do cais.
const DA_BRIGA: [&str; 3] = ["vara", "varas", "Otto"];

/// O gato entende essa palavra?
pub fn entende(palavra: &str, quest: &Quest) -> bool {
    let p = palavra.to_lowercase();
    SABE.iter().any(|s| *s == p)
        || (quest.tem(crate::quest::OUVIU_VARA) && DA_BRIGA.iter().any(|s| s.to_lowercase() == p))
}

/// Fala humana como o gato ouve: cada palavra que ele não entende vira
/// ▒▒▒ (um ▒ a cada duas letras, no mínimo dois). Palavra entre chaves
/// (`{vara}`) sai sempre legível: é a palavra que o gato está aprendendo.
pub fn como_o_gato_ouve(texto: &str, quest: &Quest) -> String {
    let mut out = String::new();
    let mut palavra = String::new();
    let mut chave = false;
    let fecha = |palavra: &mut String, chave: bool, out: &mut String| {
        if palavra.is_empty() {
            return;
        }
        if chave || entende(palavra, quest) {
            out.push_str(palavra);
        } else {
            let n = (palavra.chars().count() + 1) / 2;
            for _ in 0..n.max(2) {
                out.push('▒');
            }
        }
        palavra.clear();
    };
    for c in texto.chars() {
        match c {
            '{' => {
                fecha(&mut palavra, false, &mut out);
                chave = true;
            }
            '}' => {
                fecha(&mut palavra, true, &mut out);
                chave = false;
            }
            c if c.is_alphanumeric() || c == '-' => palavra.push(c),
            c => {
                fecha(&mut palavra, chave, &mut out);
                out.push(c);
            }
        }
    }
    fecha(&mut palavra, chave, &mut out);
    out
}

/// A briga do Ben com a Lou no cais, que o Prismo ouve parado perto dos
/// dois. Em loop; as palavras entre chaves saem legíveis.
pub const BRIGA: [(&str, &str); 8] = [
    ("Ben", "Hoje o {peixe} vem. Com essa {vara} do {Otto} não tem erro."),
    ("Lou", "Quem ensinou o {Otto} a fazer {vara} fui eu, Ben."),
    ("Ben", "Mentira! O {Otto} fazia {vara} antes de você nascer."),
    ("Lou", "E o {peixe}? Faz três dias que você não pega nada."),
    ("Ben", "É a maré. A {vara} é boa. A melhor da cidade."),
    ("Lou", "Boa é a {vara} velha que ele deixa na janela de noite."),
    ("Ben", "Aquela? Ele jura que é pra ninguém pegar..."),
    ("Lou", "O {Otto} quer é que alguém pesque as carpas da fonte. Eu sei."),
];

/// O que um morador diz para o Prismo, já como o gato ouve. `None`: fala
/// a de sempre. Pode ligar uma flag (`boato_fonte`, `ouviu_vara`).
pub fn fala(id: &str, noite: bool, perto_da_fonte: bool, quest: &mut Quest) -> Option<String> {
    let base = id.trim_end_matches(|c: char| c.is_ascii_digit());
    let humano = |t: &str, q: &Quest| Some(como_o_gato_ouve(t, q));
    match base {
        "gato_de_rua" if id == "gato_de_rua1" && quest.tem(crate::quest::TEM_CARPA) => {
            quest.desliga(crate::quest::TEM_CARPA);
            quest.liga(crate::quest::PRETO_LIBERADO);
            Some(
                "Mrrrau! (come a carpa inteirinha; o bando para de chiar e te cerca ronronando)"
                    .to_string(),
            )
        }
        "gato_de_rua" if id == "gato_de_rua1" && quest.tem(crate::quest::PRETO_LIBERADO) => {
            Some("Prrr. (encosta a cabeça na sua: você é da turma agora)".to_string())
        }
        "gato_de_rua" if id == "gato_de_rua1" => Some(if noite {
            quest.liga(crate::quest::VIU_BMO_FONTE);
            "Fssst! (olha a carpa, olha para você, olha a carpa de novo)".to_string()
        } else {
            "Mrrrau. (magro, de olho no lixo; o bando chia atrás dele)".to_string()
        }),
        "npc_feirante" => {
            quest.liga(crate::quest::BOATO_FONTE);
            humano(
                "As carpinhas da fonte deixam os gatos doidos. Mas o Guarda Marco enxota quem chega perto.",
                quest,
            )
        }
        "passante" if perto_da_fonte && !noite => {
            quest.liga(crate::quest::BOATO_FONTE);
            humano(
                "Foi o Otto que trouxe essas carpas. O prefeito proibiu pescar. Gato nenhum pega um peixe desses.",
                quest,
            )
        }
        "npc_marco" => humano(
            if quest.tem(crate::quest::BOATO_FONTE) {
                "Nem pense, gato. Essas carpas são do prefeito. Peixe da fonte não é comida."
            } else {
                "Circulando, circulando. Ordem do prefeito."
            },
            quest,
        ),
        "npc_ben" => {
            quest.liga(crate::quest::OUVIU_VARA);
            humano(
                "Quer {peixe}, gatinho? Eu pego o maior do rio. É a {vara} do {Otto}, sabe.",
                quest,
            )
        }
        "npc_lou" if noite => humano(
            "Ainda acordado, gatinho? Eu também. Essas redes não se consertam sozinhas.",
            quest,
        ),
        "npc_lou" => {
            quest.liga(crate::quest::OUVIU_VARA);
            humano(
                "Não escuta o Ben. A {vara} é boa porque eu ensinei o {Otto}.",
                quest,
            )
        }
        "npc_nina" => humano(
            "Gato! G-A-T-O. Vô, o gato quer {peixe}! Ele tá com fome!",
            quest,
        ),
        "npc_otto" => humano(
            "Varas de bambu, feitas à mão. As carpas da fonte? Fui eu que trouxe. E agora não pode pescar.",
            quest,
        ),
        _ => None,
    }
}

// --- A oficina do Otto: a vara e o Rufus -------------------------------------

/// O que o Rufus está fazendo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cao {
    /// Dormindo no capacho ("Zzz").
    Dorme,
    /// Ouviu alguma coisa: levanta a cabeça ("?") pelo tempo que falta.
    Ouviu(f64),
    /// Latindo, com a luz da casa do Otto acesa, pelo tempo que falta.
    Late(f64),
    /// De dia: acordado, deitado do lado do Otto.
    Acordado,
}

/// Quanto o Rufus escuta (px): correndo 6 tiles, andando 2.
pub const OUVE_CORRENDO: f64 = 96.0;
pub const OUVE_ANDANDO: f64 = 32.0;
/// Quanto tempo o "?" fica no ar, e quanto ele late.
pub const DESCONFIA: f64 = 3.0;
pub const LATINDO: f64 = 20.0;
/// Velocidade (px/s) acima da qual o gato está correndo.
const CORRE: f64 = 55.0;

pub struct Oficina {
    pub mapa: &'static str,
    pub vara: (f64, f64),
    pub rufus: (f64, f64),
    pub cao: Cao,
    /// O tempo desde o "?" (dá um respiro antes de latir).
    ouvindo: f64,
    ultimo: Option<(f64, f64)>,
}

/// O que aconteceu na oficina neste passo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NaOficina {
    Ouviu,
    Latiu,
}

impl Oficina {
    pub fn do_mapa(room: &Room) -> Option<Oficina> {
        let ponto = |n: &str| {
            room.data
                .points
                .iter()
                .find(|p| p.0 == n)
                .map(|p| (p.1 as f64, p.2 as f64))
        };
        Some(Oficina {
            mapa: room.data.name,
            vara: ponto(VARA)?,
            rufus: ponto(RUFUS)?,
            cao: Cao::Acordado,
            ouvindo: 0.0,
            ultimo: None,
        })
    }

    /// A luz da casa do Otto está acesa (o Rufus latiu)?
    pub fn luz_acesa(&self) -> bool {
        matches!(self.cao, Cao::Late(_))
    }

    /// Um passo. `gato`: onde está o Prismo; `escondido`: dentro da moita
    /// (andar ali não faz barulho).
    pub fn step(
        &mut self,
        dt: f64,
        noite: bool,
        gato: (f64, f64),
        escondido: bool,
    ) -> Option<NaOficina> {
        // Pulo grande (trocou de mapa, foi enxotado): não é barulho.
        let vel = self.ultimo.map_or(0.0, |(x, y)| {
            let d = (gato.0 - x).hypot(gato.1 - y);
            if d > 20.0 {
                0.0
            } else {
                d / dt.max(1e-6)
            }
        });
        self.ultimo = Some(gato);
        if !noite {
            self.cao = Cao::Acordado;
            return None;
        }
        let raio = if escondido || vel < 4.0 {
            0.0
        } else if vel > CORRE {
            OUVE_CORRENDO
        } else {
            OUVE_ANDANDO
        };
        let barulho = (gato.0 - self.rufus.0).hypot(gato.1 - self.rufus.1) < raio;
        match self.cao {
            Cao::Acordado => self.cao = Cao::Dorme,
            Cao::Dorme => {
                if barulho {
                    self.cao = Cao::Ouviu(DESCONFIA);
                    self.ouvindo = 0.0;
                    return Some(NaOficina::Ouviu);
                }
            }
            Cao::Ouviu(t) => {
                self.ouvindo += dt;
                if barulho && self.ouvindo > 0.8 {
                    self.cao = Cao::Late(LATINDO);
                    return Some(NaOficina::Latiu);
                }
                self.cao = if t - dt <= 0.0 { Cao::Dorme } else { Cao::Ouviu(t - dt) };
            }
            Cao::Late(t) => {
                self.cao = if t - dt <= 0.0 { Cao::Dorme } else { Cao::Late(t - dt) };
            }
        }
        None
    }
}

/// O Rufus (cachorro velho, caramelo, orelha caída): pixels em volta dos
/// pés, dormindo (deitado) ou de cabeça erguida.
pub fn rufus_pixels(cao: Cao, relogio: f64) -> Vec<(i32, i32, u32)> {
    const PELO: u32 = 0xc48a4a;
    const ESCURO: u32 = 0x8a5a32;
    const FOCINHO: u32 = 0x3a2c30;
    let deitado = [
        "....ee......",
        "...pppp.....",
        ".pppppppppp.",
        "nppppppppppt",
        ".ppppppppppp",
    ];
    let em_pe = [
        "..ee........",
        ".pppp.......",
        "npppp.......",
        ".ppppppppppt",
        ".pppppppppp.",
        ".p..p..p..p.",
    ];
    let latindo = matches!(cao, Cao::Late(_)) && (relogio * 6.0).sin() > 0.0;
    let rows: &[&str] = match cao {
        Cao::Dorme => &deitado,
        _ => &em_pe,
    };
    let mut px = Vec::new();
    let h = rows.len() as i32;
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.chars().enumerate() {
            let c = match ch {
                'p' => PELO,
                'e' => ESCURO,
                'n' => FOCINHO,
                't' => ESCURO,
                _ => continue,
            };
            let dy = if latindo && y < 3 { -1 } else { 0 };
            px.push((x as i32 - 6, y as i32 - h + dy, c));
        }
    }
    px
}

// --- As carpinhas da fonte ---------------------------------------------------

/// Uma carpinha nadando.
#[derive(Clone, Debug)]
pub struct Carpa {
    pub x: f64,
    pub y: f64,
    pub ang: f64,
    vel: f64,
    vira: f64,
    pub cor: u32,
    /// Pulando para fora da água: tempo que falta (s).
    pub pulo: f64,
}

/// O tanque da fonte com as carpas: onde tem água (máscara), a
/// profundidade em que elas são desenhadas e as próprias carpas.
pub struct Lago {
    /// O mapa da fonte.
    pub mapa: &'static str,
    /// O meio do tanque.
    pub cx: f64,
    pub cy: f64,
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    /// Água boa para nadar (longe da beira), por pixel do retângulo.
    nada: Vec<bool>,
    /// Água até a beira (para saber se o BMO está na beira).
    agua: Vec<bool>,
    pub depth: i32,
    pub carpas: Vec<Carpa>,
    /// Até a próxima patada do BMO (s).
    patada: f64,
    /// Ondinhas na água: x, y, idade (s).
    pub ondas: Vec<(f64, f64, f64)>,
}

/// Cor de água (azul) num pixel 0xRRGGBB?
fn e_agua(c: u32) -> bool {
    if c == 0 {
        return false;
    }
    let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
    b > r + 30 && b + 10 >= g
}

/// Quanto a beira fica longe das carpas (px): o gato não alcança.
const LONGE_DA_BEIRA: i32 = 7;

/// Quantas carpas tem na fonte.
pub const CARPAS: usize = 5;

const CORES: [u32; CARPAS] = [0xf08a3c, 0xfbf2e4, 0xe8622e, 0xf6b04a, 0xfbf2e4];

impl Lago {
    /// O tanque da fonte do mapa (se o mapa tem o ponto `fonte_carpas`).
    pub fn do_mapa(room: &Room) -> Option<Lago> {
        let &(_, fx, _) = room.data.points.iter().find(|p| p.0 == FONTE)?;
        let i = room
            .objs
            .iter()
            .position(|o| o.name == "piscina" && o.x <= fx && fx < o.x + o.w)?;
        Self::do_objeto(room, i)
    }

    fn do_objeto(room: &Room, i: usize) -> Option<Lago> {
        let t: &Obj = &room.objs[i];
        let depth = if t.flat { t.y } else { t.depth + 1 };
        let (w, h) = (t.w, t.h);
        let mut agua: Vec<bool> = t.px.iter().map(|&c| e_agua(c)).collect();
        // O que está desenhado por cima da água (o chafariz no meio) não
        // é água.
        for (j, o) in room.objs.iter().enumerate() {
            if j == i || o.flat || o.depth < depth {
                continue;
            }
            for y in o.y.max(t.y)..(o.y + o.h).min(t.y + h) {
                for x in o.x.max(t.x)..(o.x + o.w).min(t.x + w) {
                    if o.hit(x, y) {
                        agua[((y - t.y) * w + x - t.x) as usize] = false;
                    }
                }
            }
        }
        // Longe da beira: água num quadrado de LONGE_DA_BEIRA em volta.
        let r = LONGE_DA_BEIRA;
        let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && agua[(y * w + x) as usize];
        let mut nada = vec![false; agua.len()];
        for y in 0..h {
            for x in 0..w {
                nada[(y * w + x) as usize] = at(x, y)
                    && at(x - r, y)
                    && at(x + r, y)
                    && at(x, y - r)
                    && at(x, y + r)
                    && at(x - r, y - r)
                    && at(x + r, y + r)
                    && at(x - r, y + r)
                    && at(x + r, y - r);
            }
        }
        let livres: Vec<(i32, i32)> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| nada[(y * w + x) as usize])
            .collect();
        if livres.is_empty() {
            return None;
        }
        let carpas = (0..CARPAS)
            .map(|k| {
                // Espalhadas pelo tanque (a lista vem linha por linha).
                let (x, y) = livres[(k * livres.len() / CARPAS + livres.len() / (2 * CARPAS)) % livres.len()];
                Carpa {
                    x: (t.x + x) as f64,
                    y: (t.y + y) as f64,
                    ang: k as f64 * 1.3,
                    vel: 6.0 + k as f64 * 1.1,
                    vira: 0.0,
                    cor: CORES[k],
                    pulo: 0.0,
                }
            })
            .collect();
        Some(Lago {
            mapa: room.data.name,
            cx: (t.x + w / 2) as f64,
            cy: (t.y + h / 2) as f64,
            x0: t.x,
            y0: t.y,
            w,
            h,
            nada,
            agua,
            depth,
            carpas,
            patada: 4.0,
            ondas: Vec::new(),
        })
    }

    fn pode(&self, x: f64, y: f64) -> bool {
        let (x, y) = (x.round() as i32 - self.x0, y.round() as i32 - self.y0);
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.nada[(y * self.w + x) as usize]
    }

    /// Tem água a menos de `r` px de (x, y)?
    pub fn agua_perto(&self, x: f64, y: f64, r: f64) -> bool {
        let n = 12;
        (0..=n).any(|k| {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            [r * 0.5, r].iter().any(|&d| {
                let (px, py) = (
                    (x + a.cos() * d).round() as i32 - self.x0,
                    (y + a.sin() * d).round() as i32 - self.y0,
                );
                px >= 0
                    && py >= 0
                    && px < self.w
                    && py < self.h
                    && self.agua[(py * self.w + px) as usize]
            })
        })
    }

    /// Um passo: as carpas nadam (fogem do gato que chega na beira) e o
    /// BMO, se está na beira, dá patada na água de vez em quando. Devolve
    /// onde caiu a patada (para o respingo e o "Fssst!").
    pub fn step(
        &mut self,
        dt: f64,
        gato: Option<(f64, f64)>,
        bmo: Option<(f64, f64)>,
    ) -> Option<(f64, f64)> {
        for o in &mut self.ondas {
            o.2 += dt;
        }
        self.ondas.retain(|o| o.2 < 1.2);
        for k in 0..self.carpas.len() {
            let mut c = self.carpas[k].clone();
            if c.pulo > 0.0 {
                c.pulo = (c.pulo - dt).max(0.0);
                if c.pulo == 0.0 {
                    self.ondas.push((c.x, c.y, 0.0));
                }
                self.carpas[k] = c;
                continue;
            }
            c.vira -= dt;
            if c.vira <= 0.0 {
                c.ang += crate::rng::rnd_range(-1.2, 1.2);
                c.vira = crate::rng::rnd_range(0.8, 2.6);
            }
            // Foge de quem chega perto (o Prismo ou o BMO).
            let mut vel = c.vel;
            for (gx, gy) in [gato, bmo].into_iter().flatten() {
                let d = (c.x - gx).hypot(c.y - gy);
                if d < 44.0 {
                    let fuga = (c.y - gy).atan2(c.x - gx);
                    if c.vira < 0.5 {
                        c.ang = fuga;
                    }
                    vel = c.vel * 2.6;
                }
            }
            // Bateu na beira (ou na pedra do meio): desvia para o lado que
            // dá, ou volta.
            let passo = vel * dt;
            let desvio = [0.0, 0.7, -0.7, 1.5, -1.5, 2.4, -2.4, std::f64::consts::PI]
                .into_iter()
                .map(|d| c.ang + d)
                .find(|a| self.pode(c.x + a.cos() * passo * 3.0, c.y + a.sin() * passo * 3.0));
            if let Some(a) = desvio {
                if a != c.ang {
                    c.ang = a;
                    c.vira = c.vira.max(0.8);
                }
                c.x += a.cos() * passo;
                c.y += a.sin() * passo;
            }
            self.carpas[k] = c;
        }
        // O BMO na beira, irritado: patada na água, a carpa pula e escapa.
        let (bx, by) = bmo?;
        if !self.agua_perto(bx, by, 18.0) {
            return None;
        }
        self.patada -= dt;
        if self.patada > 0.0 {
            return None;
        }
        self.patada = crate::rng::rnd_range(5.0, 9.0);
        let k = (0..self.carpas.len()).min_by(|&a, &b| {
            let da = (self.carpas[a].x - bx).hypot(self.carpas[a].y - by);
            let db = (self.carpas[b].x - bx).hypot(self.carpas[b].y - by);
            da.total_cmp(&db)
        })?;
        self.carpas[k].pulo = PULO;
        self.ondas.push((self.carpas[k].x, self.carpas[k].y, 0.0));
        Some((bx, by))
    }

    /// Os pixels das carpas e das ondinhas: (x, y, cor, opacidade).
    pub fn pixels(&self, relogio: f64) -> Vec<(i32, i32, u32, f64)> {
        let mut px = Vec::new();
        for &(x, y, idade) in &self.ondas {
            let r = 2.0 + idade * 9.0;
            let a = (1.0 - idade / 1.2) * 0.55;
            let n = (r * 4.0) as i32 + 8;
            for k in 0..n {
                let t = k as f64 / n as f64 * std::f64::consts::TAU;
                let (ox, oy) = (x + t.cos() * r, y + t.sin() * r * 0.6);
                if self.pode_agua(ox, oy) {
                    px.push((ox.round() as i32, oy.round() as i32, 0xdff4ff, a));
                }
            }
        }
        for (k, c) in self.carpas.iter().enumerate() {
            // Pulando: sobe num arco, fora da água (sem transparência).
            let (alt, a) = if c.pulo > 0.0 {
                let t = 1.0 - c.pulo / PULO;
                ((t * std::f64::consts::PI).sin() * 10.0, 1.0)
            } else {
                (0.0, 0.7)
            };
            // Desenho de 7x3 na direção que ela nada (de lado ou de pé),
            // com o rabo abanando e a mancha de koi.
            let (dx, dy) = (c.ang.cos(), c.ang.sin());
            let (ux, uy) = if dx.abs() >= dy.abs() {
                (dx.signum() as i32, 0)
            } else {
                (0, dy.signum() as i32)
            };
            let (vx, vy) = (-uy, ux);
            let abana = if ((relogio * 8.0 + k as f64 * 1.7).sin()) > 0.0 { 1 } else { -1 };
            let mancha = if c.cor == 0xfbf2e4 { 0xe8622e } else { 0xfbf2e4 };
            let (x0, y0) = (c.x.round() as i32, (c.y - alt).round() as i32);
            let mut put = |s: i32, t: i32, cor: u32| {
                px.push((x0 + ux * s + vx * t, y0 + uy * s + vy * t, cor, a));
            };
            for s in -2..=3 {
                put(s, 0, c.cor);
            }
            for s in -1..=1 {
                put(s, -1, c.cor);
                put(s, 1, c.cor);
            }
            put(0, -1, mancha);
            put(1, 0, mancha);
            put(-3, abana, escurece(c.cor));
            put(-3, 0, escurece(c.cor));
        }
        px
    }

    /// Uma carpa mordeu a isca: sai da fonte (volta ao entrar de novo).
    pub fn pesca_uma(&mut self) -> bool {
        self.carpas.pop().is_some()
    }

    fn pode_agua(&self, x: f64, y: f64) -> bool {
        let (x, y) = (x.round() as i32 - self.x0, y.round() as i32 - self.y0);
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.agua[(y * self.w + x) as usize]
    }
}

/// Quanto tempo parado na beira até a carpa morder (s).
pub const PESCA: f64 = 2.5;

/// Quanto dura o pulo da carpa (s).
const PULO: f64 = 0.7;

fn escurece(c: u32) -> u32 {
    let f = |s: u32| ((c >> s) & 255) * 3 / 4;
    (f(16) << 16) | (f(8) << 8) | f(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_gato_so_entende_algumas_palavras() {
        let mut q = Quest::default();
        let t = como_o_gato_ouve("Quer peixe, gatinho? É a vara do Otto.", &q);
        assert_eq!(t, "▒▒ peixe, gatinho? ▒▒ ▒▒ ▒▒ ▒▒ ▒▒.");
        q.liga(crate::quest::OUVIU_VARA);
        let t = como_o_gato_ouve("Quer peixe, gatinho? É a vara do Otto.", &q);
        assert_eq!(t, "▒▒ peixe, gatinho? ▒▒ ▒▒ vara ▒▒ Otto.");
    }

    #[test]
    fn chaves_saem_legiveis() {
        let q = Quest::default();
        let t = como_o_gato_ouve("Com a {vara} do {Otto}!", &q);
        assert_eq!(t, "▒▒ ▒▒ vara ▒▒ Otto!");
    }

    #[test]
    fn falas_ligam_as_pistas() {
        let mut q = Quest::default();
        assert!(fala("npc_padaria", false, false, &mut q).is_none());
        fala("npc_feirante2", false, false, &mut q);
        assert!(q.tem(crate::quest::BOATO_FONTE));
        fala("npc_lou", false, false, &mut q);
        assert!(q.tem(crate::quest::OUVIU_VARA));
        fala("gato_de_rua1", true, false, &mut q);
        assert!(q.tem(crate::quest::VIU_BMO_FONTE));
    }
}
