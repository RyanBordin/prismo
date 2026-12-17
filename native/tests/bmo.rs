// Quest do gato preto, parte 3: a fonte com as carpinhas, o BMO rondando
// a fonte de noite e o pessoal do cais com rotina de dia e de noite.
//
// O mapa de Rivera só existe com o pack de arte, então o teste monta uma
// "pracinha" em cima do esgoto (que vem embutido): um tanque de água, as
// casas do cais e os pontos que o gerador da cidade põe.
use prismo::bmo::{self, Lago};
use prismo::casa::{ObjData, Room, RoomData};
use prismo::esgoto;
use prismo::povo::{livre_perto, Povo};
use prismo::quest::Quest;

const AGUA: u32 = 0xff3a7bd5;
const PEDRA: u32 = 0xff9a9aa2;

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

/// Pixels de um objeto (RLE de índices da paleta) com `cor(x, y)`.
fn rle(w: i32, h: i32, cor: impl Fn(i32, i32) -> u16) -> &'static [u8] {
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            out.push(0u8);
            out.extend_from_slice(&cor(x, y).to_le_bytes());
        }
    }
    leak(out)
}

/// Um lugar livre do esgoto para o teste (o primeiro ponto de mendigo).
fn livre(base: &'static RoomData, dx: f64, dy: f64) -> (i32, i32) {
    let room = Room::new(base);
    let &(_, x, y) = base
        .points
        .iter()
        .find(|p| p.0.starts_with("npc_mendigo"))
        .unwrap();
    let (x, y) = livre_perto(&room, x as f64 + dx, y as f64 + dy, 300.0).unwrap();
    (x as i32, y as i32)
}

/// A pracinha: o tanque (água com beira de pedra e uma pedra no meio, que
/// faz de chafariz), as casas do cais, a prefeitura e os pontos.
fn pracinha() -> &'static RoomData {
    let base = esgoto::sala();
    let mut pal = base.pal.to_vec();
    let ia = pal.len() as u16;
    pal.push(AGUA);
    let ip = pal.len() as u16;
    pal.push(PEDRA);
    let (fx, fy) = livre(base, 0.0, 0.0);
    let (tw, th) = (80, 60);
    let tanque = ObjData {
        name: "piscina",
        kind: "plano",
        x: fx - tw / 2,
        y: fy - th / 2,
        w: tw,
        h: th,
        foot: 0,
        px: rle(tw, th, |x, y| {
            let beira = x < 4 || y < 4 || x >= tw - 4 || y >= th - 4;
            let meio = (x - tw / 2).abs() < 8 && (y - th / 2).abs() < 8;
            if beira || meio {
                ip
            } else {
                ia
            }
        }),
    };
    let casa = |name: &'static str, (x, y): (i32, i32)| ObjData {
        name,
        kind: "plano",
        x: x - 8,
        y: y - 30,
        w: 16,
        h: 16,
        foot: 0,
        px: rle(16, 16, |_, _| ip),
    };
    let cais = livre(base, 160.0, 0.0);
    let mut objects = base.objects.to_vec();
    objects.push(tanque);
    objects.push(casa("casa_cais_356", livre(base, 120.0, 60.0)));
    objects.push(casa("casa_cais_359", livre(base, 200.0, 60.0)));
    objects.push(casa("prefeitura", livre(base, -150.0, -40.0)));
    objects.push(casa("casa_centro_7", livre(base, -150.0, -10.0)));
    objects.push(casa("casa_centro_8", livre(base, 200.0, -60.0)));
    let mut points: Vec<(&'static str, i32, i32)> = base
        .points
        .iter()
        .filter(|p| !p.0.starts_with("npc_") && !p.0.starts_with("gato_"))
        .copied()
        .collect();
    let baixada = livre(base, -120.0, 40.0);
    points.extend([
        ("npc_pescador1", cais.0, cais.1),
        ("npc_pescador2", cais.0, cais.1),
        ("npc_padaria", fx + 60, fy - 50),
        ("npc_feirante1", fx - 60, fy + 50),
        ("npc_guarda_portao1", fx - 90, fy),
        ("gato_de_rua1", baixada.0, baixada.1),
        ("gato_de_rua2", baixada.0 + 10, baixada.1),
        ("gato_de_rua3", baixada.0 - 10, baixada.1),
    ]);
    Box::leak(Box::new(RoomData {
        name: "rivera",
        pal: leak(pal),
        objects: leak(objects),
        points: leak(points),
        ..*base
    }))
}

fn tem(p: &Povo, id: &str) -> bool {
    p.gente.iter().any(|g| g.id == id)
}

#[test]
fn a_quest_poe_o_pessoal_na_cidade() {
    let city = pracinha();
    let d = bmo::com_quest(city);
    assert!(std::ptr::eq(d, bmo::com_quest(city)), "monta uma vez só");
    let nomes: Vec<&str> = d.points.iter().map(|p| p.0).collect();
    for n in [
        bmo::FONTE,
        "npc_ben@dia",
        "npc_lou@dia",
        "npc_nina@dia",
        "npc_lou@noite",
        "npc_otto@dia",
        "npc_marco@dia",
        "gato_de_rua1@noite",
    ] {
        assert!(nomes.contains(&n), "falta o ponto {n}");
    }
    assert!(!nomes.contains(&"npc_pescador1"), "os pescadores viraram Ben e Lou");
    assert_eq!(bmo::casa_do_marco(d), Some("casa_centro_7"));
    // Todo morador da quest tem casa.
    for m in &bmo::MORADORES {
        assert!(!m.casa.is_empty() && !m.dia.is_empty() && !m.noite.is_empty());
    }
}

#[test]
fn de_dia_e_de_noite_o_povo_troca() {
    let room = Room::new(bmo::com_quest(pracinha()));
    let dia = Povo::do_mapa(&room, false);
    for id in ["npc_ben", "npc_lou", "npc_nina", "npc_otto", "npc_marco", "npc_padaria"] {
        assert!(tem(&dia, id), "{id} de dia");
    }
    assert!(dia.gente.iter().any(|g| g.id.starts_with("passante")));
    let bmo_dia = dia.gente.iter().find(|g| g.id == "gato_de_rua1").unwrap();
    assert_eq!(bmo_dia.nome, "BMO");

    let noite = Povo::do_mapa(&room, true);
    for id in ["npc_ben", "npc_nina", "npc_otto", "npc_marco", "npc_padaria", "npc_feirante1"] {
        assert!(!tem(&noite, id), "{id} vai para casa de noite");
    }
    assert!(tem(&noite, "npc_lou"), "a Lou conserta redes na varanda");
    assert!(tem(&noite, "npc_guarda_portao1"), "o guarda do portão fica");
    assert!(!noite.gente.iter().any(|g| g.id.starts_with("passante")));
    // O BMO vai para a beira da fonte; o bando fica dormindo.
    let lago = Lago::do_mapa(&room).expect("a fonte tem água");
    let b = noite.gente.iter().find(|g| g.id == "gato_de_rua1").unwrap();
    assert!((b.x - lago.cx).hypot(b.y - lago.cy) < 90.0, "BMO na fonte");
    let lou_dia = dia.gente.iter().find(|g| g.id == "npc_lou").unwrap();
    let lou_noite = noite.gente.iter().find(|g| g.id == "npc_lou").unwrap();
    assert!((lou_dia.x - lou_noite.x).hypot(lou_dia.y - lou_noite.y) > 20.0);
    for g in noite.gente.iter().filter(|g| g.id == "gato_de_rua2" || g.id == "gato_de_rua3") {
        assert_eq!(g.pose, prismo::povo::Pose::Dorme);
    }
}

#[test]
fn as_carpas_nadam_longe_da_beira_e_pulam_na_patada() {
    let room = Room::new(bmo::com_quest(pracinha()));
    let mut lago = Lago::do_mapa(&room).expect("a fonte tem água");
    assert_eq!(lago.carpas.len(), bmo::CARPAS);
    let dentro = |l: &Lago| {
        l.carpas.iter().all(|c| {
            let (x, y) = (c.x - l.x0 as f64, c.y - l.y0 as f64);
            // longe da beira de pedra (4 px) e da pedra do meio
            x > 8.0 && y > 8.0 && x < (l.w - 8) as f64 && y < (l.h - 8) as f64
                && !((x - l.w as f64 / 2.0).abs() < 10.0 && (y - l.h as f64 / 2.0).abs() < 10.0)
        })
    };
    assert!(dentro(&lago));
    let inicio: Vec<(f64, f64)> = lago.carpas.iter().map(|c| (c.x, c.y)).collect();
    // Meio minuto nadando, com o Prismo na beira assustando.
    let gato = Some((lago.x0 as f64 - 4.0, lago.cy));
    for _ in 0..1800 {
        lago.step(1.0 / 60.0, gato, None);
        assert!(dentro(&lago), "carpa saiu da água boa");
    }
    let mexeu = lago
        .carpas
        .iter()
        .zip(&inicio)
        .filter(|(c, i)| (c.x - i.0).hypot(c.y - i.1) > 3.0)
        .count();
    assert!(mexeu >= 3, "as carpas nadam");
    // O BMO na beira: em até 12 s dá uma patada e uma carpa pula.
    let bmo = Some((lago.x0 as f64 - 2.0, lago.cy + 6.0));
    let mut patadas = 0;
    let mut pulou = false;
    for _ in 0..720 {
        if lago.step(1.0 / 60.0, None, bmo).is_some() {
            patadas += 1;
        }
        pulou |= lago.carpas.iter().any(|c| c.pulo > 0.0);
    }
    assert!(patadas >= 1 && pulou, "patada do BMO");
    assert!(!lago.pixels(0.0).is_empty());
    // Longe da água, nada de patada.
    let longe = Some((lago.x0 as f64 - 60.0, lago.cy));
    assert!((0..900).all(|_| lago.step(1.0 / 60.0, None, longe).is_none()));
}

#[test]
fn falas_da_quest_em_ilegivel() {
    let mut q = Quest::default();
    let t = bmo::fala("npc_ben", false, false, &mut q).unwrap();
    assert!(t.contains('▒') && t.contains("peixe") && t.contains("vara"));
    assert!(q.tem(prismo::quest::OUVIU_VARA));
    // Depois da briga o gato entende "vara" e "Otto" em qualquer fala.
    let t = bmo::fala("npc_otto", false, false, &mut q).unwrap();
    assert!(t.contains('▒'));
    let t = bmo::como_o_gato_ouve("Cadê a vara do Otto?", &q);
    assert!(t.contains("vara") && t.contains("Otto"));
}

/// Prévia das carpas (BMO_FILME=pasta): quadros PPM do tanque da
/// pracinha com o BMO na beira.
#[test]
#[ignore]
fn filme_das_carpas() {
    let Ok(pasta) = std::env::var("BMO_FILME") else {
        return;
    };
    let room = Room::new(bmo::com_quest(pracinha()));
    let mut lago = Lago::do_mapa(&room).unwrap();
    let t = room.objs.iter().find(|o| o.name == "piscina").unwrap();
    let (w, h) = (t.w + 20, t.h + 20);
    let bmo = Some((lago.x0 as f64 - 2.0, lago.cy + 6.0));
    for f in 0..240 {
        lago.step(1.0 / 30.0, None, bmo);
        if f % 4 != 0 {
            continue;
        }
        let mut px = vec![0x6a8a4au32; (w * h) as usize];
        for y in 0..t.h {
            for x in 0..t.w {
                let c = t.px[(y * t.w + x) as usize];
                if c != 0 {
                    px[((y + 10) * w + x + 10) as usize] = c & 0xffffff;
                }
            }
        }
        for (x, y, c, a) in lago.pixels(f as f64 / 30.0) {
            let (x, y) = (x - t.x + 10, y - t.y + 10);
            if x >= 0 && y >= 0 && x < w && y < h {
                let o = &mut px[(y * w + x) as usize];
                let mix = |s: u32| {
                    let (p, q) = ((*o >> s) & 255, (c >> s) & 255);
                    ((p as f64 * (1.0 - a) + q as f64 * a) as u32) << s
                };
                *o = mix(16) | mix(8) | mix(0);
            }
        }
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        for c in px {
            out.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
        std::fs::write(format!("{pasta}/carpas{:03}.ppm", f / 4), out).unwrap();
    }
}
