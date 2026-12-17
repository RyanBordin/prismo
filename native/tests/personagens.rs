//! A pasta personagens/: o que o jogo precisa está lá e volta igual.

use prismo::personagens::{self, Img, NPC_H, NPC_POSES, NPC_W};
use std::path::Path;

fn salvar(path: &Path, w: i32, h: i32, px: impl Iterator<Item = (i32, i32, u32)>) {
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (x, y, c) in px {
        assert!(
            (0..w).contains(&x) && (0..h).contains(&y),
            "{}: {x},{y}",
            path.display()
        );
        let i = ((y * w + x) * 4) as usize;
        rgba[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let f = std::fs::File::create(path).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&rgba).unwrap();
}

/// Os NPCs de cada região (pontos `npc_*` dos mapas, sem o "npc_") e
/// quantos passantes cada uma tem.
const NPCS: &[(&str, &str, usize)] = &[
    ("rivera", "alfaiate aprendiz banco barqueiro bibliotecario boticario catador cocheiro contrabandista correio crianca_rica curandeira dona_da_horta feirante1 feirante2 feirante3 feirante4 ferreiro garcom guarda_lirios guarda_portao1 guarda_portao2 guarda_prefeitura guarda_prefeitura2 inventor jardineiro lavadeira loja_moveis mendigo_sabe_tudo menino_de_rua mercearia moleiro mordomo nobre1 nobre2 nobre3 padaria peixaria pescador1 pescador2 prefeito professora sacerdotisa secretaria serralheiro taverna velho_da_luneta vizinha2 vizinho1", 40),
    ("esgoto", "mendigo_chefe mendigo_contador mendigo_cozinheira mendigo_menino mendigo_musico mendigo_velha", 0),
    ("praia", "menina_das_conchas morador_praia1 morador_praia2 peixeira pescadora rendeira salva_vidas velho_do_mar", 8),
    ("pantano", "barqueira erveira morador_brejo1 morador_brejo2 pescador_brejo ribeirinho", 6),
    ("deserto", "aguadeiro anciao_do_deserto guarda_caravana mercador_deserto morador_deserto1 morador_deserto2 morador_deserto3 oleira tecela", 8),
];

fn ids(nomes: &str, passantes: usize) -> Vec<String> {
    nomes
        .split_whitespace()
        .map(String::from)
        .chain((1..=passantes).map(|k| format!("passante{k}")))
        .collect()
}

/// Gera os PNGs dos NPCs a partir do sorteio (só os que ainda não têm
/// pasta): `cargo test --test personagens -- --ignored exporta_npcs`.
/// Para refazer um, apague a pasta dele antes.
#[test]
#[ignore]
fn exporta_npcs() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../personagens/npcs");
    for &(regiao, nomes, passantes) in NPCS {
        for id in ids(nomes, passantes) {
            let dir = raiz.join(regiao).join(&id);
            if dir.exists() {
                continue;
            }
            let q = prismo::povo::quadros_sorteados(regiao, &id);
            for (pose, px) in NPC_POSES.iter().zip(&q) {
                salvar(
                    &dir.join(format!("{pose}.png")),
                    NPC_W,
                    NPC_H,
                    px.iter()
                        .map(|&(x, y, c)| (x as i32 - 4 + NPC_W / 2, y as i32 + NPC_H - 1, c)),
                );
            }
        }
    }
}

#[test]
fn npcs_desenhados_sao_os_do_sorteio() {
    // Enquanto ninguém mexeu, o PNG é igual ao gerador (se mexeu, tudo bem:
    // só confere que tem as 6 poses).
    for &(regiao, nomes, passantes) in NPCS {
        for id in ids(nomes, passantes) {
            let chave = format!("{regiao}/{id}");
            let q = personagens::npc(&chave).unwrap_or_else(|| panic!("sem {chave}"));
            assert_eq!(q.len(), 6, "{chave}");
            assert!(q.iter().all(|v| !v.is_empty()), "{chave}");
        }
    }
    let mut a = personagens::npc("rivera/padaria").unwrap()[0].clone();
    let mut b = prismo::povo::quadros_sorteados("rivera", "padaria")[0].clone();
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

#[test]
fn gato_tem_os_quadros_que_o_jogo_usa() {
    let nomes: Vec<&str> = prismo::frames::frames().iter().map(|f| f.0).collect();
    for n in [
        "sit_a", "walk1", "run1", "hang", "fall", "sleep1", "loaf", "groom1", "r_walk1", "r_run1",
        "r_atk1", "r_guard", "r_aim", "r_swim1", "r_roll1", "r_sleep9",
    ] {
        assert!(nomes.contains(&n), "falta gato/{n}.png");
    }
    // Volta igual: as armas viram letras.
    let g = prismo::frames::rows("r_guard").unwrap();
    assert!(g.iter().any(|r| r.contains('i')));
    assert!(g.iter().any(|r| r.contains('#')));
}

#[test]
fn monstros_tem_todos_os_quadros() {
    let p = personagens::get();
    assert!(p.avisos.is_empty(), "{:?}", p.avisos);
    let a = prismo::bestiario::artes();
    assert_eq!(a.len(), prismo::bestiario::INFO.len());
    for m in a {
        assert_eq!(m.quadros.len(), prismo::bestiario::QUADROS_POR_MONSTRO);
        // (O Seixo afundado tem quadros vazios de propósito.)
        assert!(m.quadros.iter().any(|q| !q.is_empty()), "{}", m.nome);
    }
    // O tamanho de cada um é o mesmo que o bestiário antigo media.
    let antes = [
        (6, 11),
        (6, 13),
        (11, 13),
        (8, 19),
        (10, 11),
        (9, 11),
        (5, 17),
        (8, 19),
        (6, 9),
        (7, 18),
        (4, 17),
        (8, 5),
        (10, 15),
        (9, 7),
        (15, 11),
        (7, 18),
        (6, 19),
        (7, 18),
        (12, 11),
        (9, 27),
        (6, 4),
        (6, 4),
        (6, 4),
        (6, 4),
        (6, 4),
        (6, 4),
        (6, 4),
        (12, 9),
        (15, 11),
        (17, 9),
        (6, 11),
    ];
    for (m, t) in a.iter().zip(antes) {
        assert_eq!((m.meia_largura, m.altura), t, "{}", m.nome);
    }
}

#[test]
fn le_png_com_paleta_e_cor_de_corpo_livre() {
    // Qualquer cor que não é de arma vira corpo.
    let img = Img {
        w: 3,
        h: 1,
        rgba: vec![1, 2, 3, 255, 0x4f, 0x7b, 0xd1, 255, 0, 0, 0, 0],
    };
    assert_eq!(personagens::linhas_gato(&img), vec!["#i.".to_string()]);
}

/// Exe de teste: mudou um PNG na pasta, o jogo pega na hora.
#[cfg(feature = "personagens-ao-vivo")]
#[test]
fn recarrega_quando_o_png_muda() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../personagens");
    let dir = std::env::temp_dir().join(format!("prismo-personagens-{}", std::process::id()));
    let gato = dir.join("gato");
    std::fs::create_dir_all(&gato).unwrap();
    std::fs::copy(src.join("gato/sit_a.png"), gato.join("sit_a.png")).unwrap();
    std::env::set_var("PRISMO_PERSONAGENS", &dir);
    let antes = prismo::frames::rows("sit_a").unwrap().to_vec();
    let t = prismo::layout::Table::simple();
    let pose = prismo::layout::Pose {
        frame: "sit_a",
        face: 1,
        mode: prismo::layout::Mode::Stand,
        shear: 0.0,
        zzz: -1,
    };
    let n0 = t.pixels(&pose).len();
    personagens::ao_vivo::olhar_agora(); // primeira olhada: só anota
    std::thread::sleep(std::time::Duration::from_millis(1100));
    // Um sit_a novo: um quadrado 4x4.
    salvar(
        &gato.join("sit_a.png"),
        4,
        4,
        (0..16).map(|i| (i % 4, i / 4, 0x123456)),
    );
    std::thread::sleep(std::time::Duration::from_millis(800));
    assert!(personagens::ao_vivo::olhar_agora(), "não recarregou");
    let depois = prismo::frames::rows("sit_a").unwrap();
    assert_ne!(antes, depois);
    assert_eq!(depois, &["####"; 4]);
    // Quem guardou a skin simples vê o quadro novo.
    assert_eq!(t.pixels(&pose).len(), 16);
    assert_ne!(n0, 16);
    // O resto continua vindo do exe.
    assert!(prismo::frames::rows("r_walk1").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}
