// A torre dos sapos magos (tools/torre/gen.py): a torre na ilhota da lagoa
// do pântano, os 6 andares ligados por escadas, a varanda 2D do topo com a
// vista do reino (que dá a volta e muda com a hora) e o sapo mago, que
// ronda a beira, solta magia de longe e cai com a magia rebatida.
use prismo::casa::{self, House, Input, Room};
use prismo::monstros::{Kind, Mob};
use prismo::torre;

fn casa() -> Option<House> {
    if !casa::available() {
        return None;
    }
    let mut h = House::new()?;
    h.set_manual(true);
    Some(h)
}

fn passa(h: &mut House, s: f64, inp: &Input) {
    for _ in 0..(s * 60.0).round() as i32 {
        h.step(1.0 / 60.0, inp);
    }
}

/// Anda até a passagem para `dest` pelo caminho livre (sem monstros) e
/// passa por ela.
fn anda_ate(h: &mut House, dest: &str) {
    let from = h.place();
    let d = h
        .doors()
        .into_iter()
        .find(|d| d.dest == dest)
        .unwrap_or_else(|| panic!("{from} não tem passagem para {dest}"));
    let (tx, ty) = ((d.x + d.w / 2) as f64, (d.y + d.h / 2) as f64);
    let goal = h.room.nearest_free(tx, ty).unwrap();
    let mut pts = h
        .room
        .path(h.cat.x, h.cat.y, goal)
        .unwrap_or_else(|| panic!("sem caminho em {from} até a passagem para {dest}"));
    pts.push((tx, ty));
    let mut i = 0;
    for _ in 0..30000 {
        if h.place() != from {
            assert_eq!(h.place(), dest);
            return;
        }
        h.mobs.clear();
        h.pedras.clear();
        let (px, py) = pts[i.min(pts.len() - 1)];
        let (dx, dy) = (px - h.cat.x, py - h.cat.y);
        let dist = dx.hypot(dy);
        if dist < 3.0 && i < pts.len() - 1 {
            i += 1;
            continue;
        }
        let k = dist.max(1e-6);
        h.step(1.0 / 60.0, &Input { dx: dx / k, dy: dy / k, ..Default::default() });
    }
    panic!("não chegou de {from} até {dest}: gato em ({:.0}, {:.0})", h.cat.x, h.cat.y);
}

#[test]
fn os_andares_se_ligam_e_os_pontos_ficam_no_chao() {
    let nomes = torre::nomes();
    assert_eq!(nomes, ["torre_1", "torre_2", "torre_3", "torre_4", "torre_5", "torre_6", "torre_topo"]);
    for d in torre::dados().salas.iter() {
        let room = Room::new(d);
        for &(p, x, y) in d.points {
            assert!(
                room.open_at(x, y) || room.nearest_free(x as f64, y as f64).is_some(),
                "{} ponto {p} fora do chão",
                d.name
            );
        }
        for porta in d.doors {
            // a porta leva pra um mapa que existe, num ponto que existe
            let ok = if porta.dest == "pantano" {
                porta.arrive == "de_torre"
            } else {
                let dest = torre::sala(porta.dest).unwrap_or_else(|| panic!("{} -> {}", d.name, porta.dest));
                dest.points.iter().any(|p| p.0 == porta.arrive)
            };
            assert!(ok, "{} -> {}:{}", d.name, porta.dest, porta.arrive);
            // e dá pra chegar nela andando de toda chegada do andar
            let alvo = room
                .nearest_free((porta.x + porta.w / 2) as f64, (porta.y + porta.h / 2) as f64)
                .unwrap();
            for &(p, x, y) in d.points {
                assert!(
                    room.path(x as f64, y as f64, alvo).is_some(),
                    "{}: sem caminho de {p} até a porta para {}",
                    d.name,
                    porta.dest
                );
            }
        }
    }
    // cada andar é menor que o de baixo
    let ws: Vec<i32> = nomes[..6].iter().map(|n| torre::sala(n).unwrap().w).collect();
    assert!(ws.windows(2).all(|w| w[0] > w[1]), "{ws:?}");
}

#[test]
fn a_varanda_da_a_volta_sem_emenda() {
    let d = torre::sala(torre::TOPO).unwrap();
    let dd = torre::dados();
    assert_eq!(d.w, dd.volta + dd.vista);
    assert_eq!(d.camera, dd.vista);
    let bg = casa::Bg::new(d);
    // o começo e o pedaço depois de uma volta são iguais (pixel a pixel)
    for y in 0..d.h {
        for x in 0..dd.vista {
            assert_eq!(bg.at(x, y), bg.at(x + dd.volta, y), "({x}, {y})");
        }
    }
    // em cima da mureta é transparente (a vista aparece lá)
    assert_eq!(bg.at(40, 40), 0);
    assert_ne!(bg.at(40, 240), 0);
    // as camadas têm uma volta inteira cada (fator = largura / volta)
    for c in &dd.camadas {
        assert!(c.w <= dd.volta && c.w >= dd.volta / 2, "{} {}", c.nome, c.w);
    }
    assert!(torre::da_a_volta(dd.volta as f64 + dd.vista as f64) < 0.0);
    assert!(torre::da_a_volta(10.0) > 0.0);
    assert_eq!(torre::da_a_volta(dd.volta as f64 / 2.0), 0.0);
}

#[test]
fn a_vista_muda_com_a_hora() {
    let d = torre::sala(torre::TOPO).unwrap();
    let bg = casa::Bg::new(d);
    let view = (600, 76, 320, 180);
    let dia = torre::vista(&bg, 600.0, view, 12.0, 0.0);
    let noite = torre::vista(&bg, 600.0, view, 23.0, 0.0);
    let tarde = torre::vista(&bg, 600.0, view, 17.6, 0.0);
    let brilho = |v: &torre::Vista| -> f64 {
        let n = v.px.iter().zip(&v.cls).filter(|(_, &c)| c == 1).count().max(1);
        v.px
            .iter()
            .zip(&v.cls)
            .filter(|(_, &c)| c == 1)
            .map(|(&p, _)| ((p >> 16) & 255) as f64 + ((p >> 8) & 255) as f64 + (p & 255) as f64)
            .sum::<f64>()
            / n as f64
    };
    assert!(brilho(&dia) > brilho(&noite) * 2.5, "o céu da noite é escuro");
    assert!(dia.tom.is_none() && noite.tom.is_some() && tarde.tom.is_some());
    assert!(noite.cls.iter().any(|&c| c == 2), "de noite tem estrela e luz");
    assert!(!dia.cls.iter().any(|&c| c == 2), "de dia não");
    // o sol do meio-dia fica pro norte; nasce a leste e se põe a oeste
    let (az, alt) = torre::astro(12.0, false);
    assert!(az < 1.0 || az > 359.0, "{az}");
    assert!(alt > 0.99);
    assert!((torre::astro(6.0, false).0 - 90.0).abs() < 1.0);
    assert!((torre::astro(18.0, false).0 - 270.0).abs() < 1.0);
    // andando na varanda, a vista gira (o que aparece muda)
    let longe = torre::vista(&bg, 1400.0, (1400, 76, 320, 180), 12.0, 0.0);
    assert_ne!(longe.px, dia.px);
}

#[test]
fn do_pantano_ao_topo_e_de_volta() {
    let Some(mut h) = casa() else {
        eprintln!("sem a casa neste build: pulando");
        return;
    };
    if !House::map_exists("pantano") {
        eprintln!("sem o pântano neste build: pulando");
        return;
    }
    prismo::rng::seed(7);
    assert!(h.go_to("pantano", "de_floresta"));
    let d = h.room.data;
    assert!(d.objects.iter().any(|o| o.name == torre::PECA_TORRE), "a torre está no pântano");
    let (ax, ay) = torre::lugar(d);
    eprintln!("torre em ({ax}, {ay})");
    let magos = d.points.iter().filter(|p| p.0 == "m_sapo_mago").count();
    let sentinelas = d.points.iter().filter(|p| p.0.starts_with("sentinela_mago_")).count();
    assert!(magos >= 3, "{magos} sapos magos na beira");
    assert_eq!(sentinelas, 2);
    assert!(h.mobs.iter().filter(|m| m.kind == Kind::SapoMago).count() >= 5);
    assert!(h.mobs.iter().any(|m| m.alto > 50.0), "sentinela lá em cima");
    // a torre não tem escalada por fora
    anda_ate(&mut h, "torre_1");
    for n in 2..=6 {
        anda_ate(&mut h, &format!("torre_{n}"));
    }
    anda_ate(&mut h, torre::TOPO);
    assert!(h.mobs.is_empty());
    // na varanda: andando sempre pra direita o gato dá a volta
    let x0 = h.cat.x;
    let mut voltou = false;
    let mut antes = h.cat.x;
    for _ in 0..60 * 50 {
        h.step(1.0 / 60.0, &Input { dx: 1.0, run: true, ..Default::default() });
        assert_eq!(h.place(), torre::TOPO);
        if h.cat.x < antes - 100.0 {
            voltou = true;
        }
        antes = h.cat.x;
        let (vx, _, vw, _) = h.view();
        assert!(h.cat.x >= vx as f64 && h.cat.x <= (vx + vw) as f64, "a câmera acompanha");
    }
    assert!(voltou, "deu a volta (saiu de {x0:.0})");
    // e desce tudo de volta pro pântano
    anda_ate(&mut h, "torre_6");
    for n in (1..=5).rev() {
        anda_ate(&mut h, &format!("torre_{n}"));
    }
    anda_ate(&mut h, "pantano");
    let (px, py) = h.room.point("de_torre").unwrap();
    assert!((h.cat.x - px).abs() < 20.0 && (h.cat.y - py).abs() < 20.0);
}

/// Um sapo mago de frente pro gato, a `dist` dele, no chão livre de algum
/// mapa.
fn mago_perto(dist: f64) -> Option<House> {
    let mut h = casa()?;
    let mapa = ["pantano", "sala"].into_iter().find(|m| House::map_exists(m))?;
    if mapa != "sala" {
        h.go_to(mapa, "entrada");
    }
    h.mobs.clear();
    let d = h.room.data;
    for y in (24..d.h - 24).step_by(8) {
        for x in (24..d.w - 24 - dist as i32).step_by(8) {
            let ok = (0..=dist as i32 + 12).step_by(4).all(|k| h.room.open_at(x + k, y));
            if ok {
                h.put_cat(x as f64, y as f64);
                h.mobs.push(Mob::new(Kind::SapoMago, x as f64 + dist, y as f64));
                return Some(h);
            }
        }
    }
    None
}

#[test]
fn o_sapo_mago_solta_magia_de_longe_e_machuca() {
    prismo::rng::seed(3);
    let Some(mut h) = mago_perto(110.0) else {
        eprintln!("sem mapa para o sapo mago: pulando");
        return;
    };
    let vidas = h.hud.halves();
    let mut viu_magia = false;
    for _ in 0..60 * 8 {
        h.step(1.0 / 60.0, &Input::default());
        viu_magia |= h.pedras.iter().any(|p| p.magia);
        // não encosta: fica de longe
        if let Some(m) = h.mobs.first() {
            assert!((m.x - h.cat.x).hypot(m.y - h.cat.y) > 40.0);
        }
    }
    assert!(viu_magia, "soltou magia");
    assert!(h.hud.halves() < vidas, "a magia machuca");
}

#[test]
fn rebater_a_magia_derruba_o_sapo_mago() {
    prismo::rng::seed(5);
    let Some(mut h) = mago_perto(100.0) else {
        return;
    };
    let mut batidas = 0;
    for _ in 0..60 * 30 {
        let alvo = h.pedras.iter().find(|p| !p.do_gato && (p.x - h.cat.x).hypot(p.y - h.cat.y) < 24.0);
        let inp = Input {
            attack: alvo.is_some() && !h.cat.sword_live(),
            look: alvo.map(|p| (p.x - h.cat.x, p.y - h.cat.y - 6.0)),
            ..Default::default()
        };
        batidas += inp.attack as i32;
        h.step(1.0 / 60.0, &inp);
        h.hit_cool = 1e9;
        if h.mobs.is_empty() {
            break;
        }
    }
    assert!(batidas > 0);
    assert!(h.mobs.is_empty(), "o sapo mago não caiu com a magia rebatida");
}

/// Prévia (TORRE_FILME=pasta): chega na torre pela passarela com os sapos
/// atirando, sobe os andares e dá uma volta na varanda do topo de dia, à
/// tarde e de noite.
#[test]
#[ignore]
fn filme_torre() {
    let Ok(dir) = std::env::var("TORRE_FILME") else {
        return;
    };
    let Some(mut h) = casa() else { return };
    prismo::rng::seed(4);
    let pal = [0xf08a2cu32; 3];
    let look = casa::Look {
        table: prismo::layout::Table::simple(),
        pal: &pal,
        scale: 2,
    };
    let mut n = 0usize;
    let mut buf = Vec::new();
    let mut ui = Vec::new();
    let mut grava = |h: &House, buf: &mut Vec<u32>, ui: &mut Vec<u32>| {
        let (_, _, w, hh) = h.view();
        casa::render_world(h, &look, buf);
        casa::render_fx(h, buf);
        casa::render_hud(&h.hud, w, hh, buf);
        let z = prismo::ui::ZOOM;
        let (cw, ch) = (w * z, hh * z);
        ui.clear();
        ui.resize((cw * ch) as usize, 0);
        let mut c = prismo::ui::Canvas { px: ui, w: cw, h: ch };
        prismo::ui::upscale(&mut c, buf, w, hh);
        let mut s = format!("P6 {cw} {ch} 255\n").into_bytes();
        for p in ui.iter() {
            s.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(format!("{dir}/t-{n:05}.ppm"), s).unwrap();
        n += 1;
    };
    let so = std::env::var("TORRE_SO").unwrap_or_default();
    if so.is_empty() || so == "pantano" {
        // 1) Chegando na ilhota: o gato vem pela beira, os sapos atiram.
        h.go_to("pantano", "de_floresta");
        let (ax, ay) = torre::lugar(h.room.data);
        let alvo = h.room.nearest_free(ax as f64, ay as f64 + 90.0).unwrap();
        let (sx, sy) = casa::Room::center(alvo);
        h.put_cat(sx, sy + 60.0);
        let alvo2 = h.room.nearest_free(ax as f64, ay as f64 + 26.0).unwrap();
        let mut caminho = h.room.path(h.cat.x, h.cat.y, alvo2).unwrap_or_default();
        for k in 0..60 * 9 {
            if h.hud.lives <= 2 {
                h.hud.refill();
            }
            let perto = h.pedras.iter().find(|p| !p.do_gato && (p.x - h.cat.x).hypot(p.y - h.cat.y) < 26.0);
            let inp = if let Some(p) = perto {
                Input {
                    attack: !h.cat.sword_live(),
                    look: Some((p.x - h.cat.x, p.y - h.cat.y - 6.0)),
                    ..Default::default()
                }
            } else if k > 60 * 2 && !caminho.is_empty() {
                let (tx, ty) = caminho[0];
                let (dx, dy) = (tx - h.cat.x, ty - h.cat.y);
                let d = dx.hypot(dy).max(1e-6);
                if d < 4.0 {
                    caminho.remove(0);
                }
                Input { dx: dx / d * 0.6, dy: dy / d * 0.6, ..Default::default() }
            } else {
                Input::default()
            };
            h.step(1.0 / 60.0, &inp);
            if h.place() != "pantano" {
                break;
            }
            if k % 2 == 0 {
                grava(&h, &mut buf, &mut ui);
            }
        }
    }
    if so.is_empty() || so == "andares" {
        // 2) Os andares, um pouquinho de cada.
        for nome in ["torre_1", "torre_2", "torre_3", "torre_4", "torre_5", "torre_6"] {
            h.go_to(nome, "de_baixo");
            if nome == "torre_1" {
                h.go_to(nome, "de_pantano");
            }
            for k in 0..60 * 2 {
                h.step(1.0 / 60.0, &Input { dx: (k as f64 * 0.02).sin() * 0.6, dy: -0.4, ..Default::default() });
                if k % 2 == 0 {
                    grava(&h, &mut buf, &mut ui);
                }
            }
        }
    }
    if so.is_empty() || so == "topo" {
        // 3) A varanda: anda dando a volta de dia, à tarde e de noite.
        for (hora, s) in [("12", 22.0), ("17.6", 12.0), ("23", 16.0)] {
            std::env::set_var("PRISMO_HORA", hora);
            h.go_to(torre::TOPO, "de_baixo");
            for k in 0..(60.0 * s) as i32 {
                h.step(1.0 / 60.0, &Input { dx: 1.0, run: true, ..Default::default() });
                if k % 2 == 0 {
                    grava(&h, &mut buf, &mut ui);
                }
            }
        }
        std::env::remove_var("PRISMO_HORA");
    }
    if so == "chefe" {
        // 4) A luta com o arquimago no último andar: a fileira de cristais
        // aparece, apaga um por golpe e some depois que ele cai.
        h.go_to("torre_6", "de_baixo");
        let mut fim = None;
        for k in 0..60 * 30 {
            if h.hud.lives <= 2 {
                h.hud.refill();
            }
            let chefe = h.mobs.iter().find(|m| m.kind == Kind::SapoArquimago && m.alive()).map(|m| (m.x, m.y));
            let perto = h.pedras.iter().find(|p| !p.do_gato && (p.x - h.cat.x).hypot(p.y - h.cat.y) < 26.0);
            let inp = if let Some(p) = perto {
                Input { attack: !h.cat.sword_live(), look: Some((p.x - h.cat.x, p.y - h.cat.y - 6.0)), ..Default::default() }
            } else if let Some((mx, my)) = chefe.filter(|_| k > 60) {
                let (dx, dy) = (mx - h.cat.x, my - h.cat.y);
                let d = dx.hypot(dy).max(1e-6);
                if d < 30.0 {
                    Input { attack: !h.cat.sword_live(), look: Some((dx, dy - 6.0)), ..Default::default() }
                } else {
                    Input { dx: dx / d * 0.8, dy: dy / d * 0.8, ..Default::default() }
                }
            } else {
                Input::default()
            };
            h.step(1.0 / 60.0, &inp);
            if chefe.is_none() && fim.is_none() && k > 60 {
                fim = Some(k);
            }
            if k % 2 == 0 {
                grava(&h, &mut buf, &mut ui);
            }
            if fim.is_some_and(|f| k > f + 60 * 3) {
                break;
            }
        }
    }
    eprintln!("{n} quadros");
}

#[test]
fn o_sapinho_mago_anda_pulando_e_o_chefao_existe() {
    assert!(prismo::monstros::TODOS.contains(&Kind::SapoArquimago));
    assert!(Kind::SapoMago.is_mago() && Kind::SapoArquimago.is_mago());
    assert!(Kind::SapoArquimago.forte());
    prismo::rng::seed(9);
    let Some(mut h) = mago_perto(150.0) else {
        return;
    };
    let mut pulou = false;
    for _ in 0..60 * 6 {
        h.step(1.0 / 60.0, &Input::default());
        h.hit_cool = 1e9;
        if let Some(m) = h.mobs.first() {
            pulou |= m.z > 3.0;
        }
    }
    assert!(pulou, "o sapinho mago anda pulando");
}

/// Chefe parado a `dist` do gato, num chão livre.
fn chefe_perto(dist: f64) -> Option<House> {
    let mut h = mago_perto(dist)?;
    let m = h.mobs[0].clone();
    h.mobs[0] = Mob::new(Kind::SapoArquimago, m.x, m.y);
    Some(h)
}

#[test]
fn a_vida_do_chefe_e_uma_fileira_de_cristais() {
    prismo::rng::seed(11);
    let Some(mut h) = chefe_perto(120.0) else {
        return;
    };
    assert!(Kind::SapoArquimago.chefe() && !Kind::SapoMago.chefe());
    passa(&mut h, 1.0, &Input::default());
    h.hit_cool = 1e9;
    let v = h.hud.chefe.as_ref().expect("a fileira aparece na luta");
    assert_eq!(v.cristais(), 12);
    assert_eq!(v.acesos(), 12);
    assert!(v.mostra > 0.5);
    // um golpe apaga um cristal e solta lascas
    let (x, y) = (h.cat.x, h.cat.y);
    h.mobs[0].inv = 0.0;
    assert!(h.mobs[0].hit(x, y, 0.0));
    h.step(1.0 / 60.0, &Input::default());
    let v = h.hud.chefe.as_ref().unwrap();
    assert_eq!(v.acesos(), 11);
    assert!(!v.lascas.is_empty());
    // desenha sem estourar e pinta alguma coisa no alto
    let (w, hh) = h.view_size();
    let mut buf = vec![0u32; (w * hh) as usize];
    casa::render_hud(&h.hud, w, hh, &mut buf);
    assert!(buf[..(w * 40) as usize].iter().any(|&p| p != 0));
    // caiu: a fileira fica cinza um pouco e some
    h.mobs[0].hp = 0.5;
    h.mobs[0].inv = 0.0;
    h.mobs[0].hit(x, y, 0.0);
    for _ in 0..60 * 5 {
        h.step(1.0 / 60.0, &Input::default());
        h.hit_cool = 1e9;
    }
    assert!(h.hud.chefe.is_none(), "a fileira some depois que o chefe cai");
}
