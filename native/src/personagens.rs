//! Os sprites editáveis dos personagens: a pasta `personagens/` na raiz do
//! repositório, um PNG por quadro (veja `personagens/LEIA-ME.md`).
//!
//! - `gato/<quadro>.png`: os quadros do gato (o Prismo na casinha e o
//!   gatinho simples da tela, e os gatos de Rivera);
//! - `npcs/<região>/<ponto>/<pose>.png`: a roupa de cada NPC;
//! - `monstros/<região>/<monstro>/<animação><n>.png`: os monstros.
//!
//! O build.rs põe a pasta inteira dentro do exe. O exe de teste (feature
//! `personagens-ao-vivo`, que vem junto com `mapas-ao-vivo`) lê a pasta na
//! hora, por cima do que veio no exe, e recarrega quando um arquivo muda:
//! é só salvar no Aseprite e olhar o jogo.

use std::collections::HashMap;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};

/// Uma imagem RGBA.
pub struct Img {
    pub w: i32,
    pub h: i32,
    pub rgba: Vec<u8>,
}

impl Img {
    /// Cor do pixel (0xRRGGBB), ou `None` se for transparente.
    pub fn cor(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let i = ((y * self.w + x) * 4) as usize;
        let p = &self.rgba[i..i + 4];
        if p[3] < 128 {
            return None;
        }
        Some(((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32)
    }
}

/// Um quadro solto: pixels (x, y, cor) relativos aos pés.
pub type Quadro = Vec<(i8, i8, u32)>;

/// Tudo o que saiu da pasta, já no formato que o jogo usa.
pub struct Personagens {
    /// Quadros do gato: nome e as linhas ('#' corpo, '.' vazio, letras de
    /// arma), como era o `frames.rs`.
    pub gato: Vec<(&'static str, &'static [&'static str])>,
    /// Monstros, na ordem de `bestiario::INFO`.
    pub monstros: Vec<crate::bestiario::Arte>,
    /// NPCs desenhados: "regiao/ponto" → os 6 quadros.
    pub npcs: HashMap<String, Vec<Quadro>>,
    /// Avisos da leitura (arquivo que não abriu, tamanho errado...).
    pub avisos: Vec<String>,
}

// --- Cores do gato -----------------------------------------------------------

/// Cor de referência do corpo do gato nos PNGs. No jogo o corpo é pintado
/// com a cor da pelagem; qualquer cor que não seja de arma vira corpo.
pub const COR_CORPO: u32 = 0xe8893f;

/// Letras de arma dos quadros do gato e a cor de cada uma nos PNGs (a
/// primeira de cada cor é a que volta na leitura).
pub const CORES_ARMA: [(u8, u32); 12] = [
    (b's', 0xdfe6ee),
    (b'p', 0xdfe6ee),
    (b'h', 0x7a4b25),
    (b'g', 0xe0b040),
    (b'e', 0xffffff),
    (b'o', 0x9aa3b5),
    (b'i', 0x4f7bd1),
    (b'b', 0x6b3d1c),
    (b't', 0xf0f0f0),
    (b'a', 0xcaa472),
    // Ração e água nos potinhos (quadros de comer e beber).
    (b'f', 0xa0522d),
    (b'w', 0x6fb8e8),
];

/// Cor de uma letra de arma.
pub fn cor_da_arma(c: u8) -> Option<u32> {
    CORES_ARMA.iter().find(|a| a.0 == c).map(|a| a.1)
}

fn letra_do_pixel(c: Option<u32>) -> u8 {
    match c {
        None => b'.',
        Some(c) => CORES_ARMA.iter().find(|a| a.1 == c).map_or(b'#', |a| a.0),
    }
}

// --- Regras de cada pasta ----------------------------------------------------

/// NPC: quadro de 16x24, pés no pixel (8, 23); x volta para a régua antiga
/// (0 a 7, com os pés entre o 3 e o 4).
pub const NPC_POSES: [&str; 6] = ["parado1", "parado2", "anda1", "anda2", "anda3", "anda4"];
/// Monstro: quadro de 48x40, pés no pixel (24, 32).
pub const MONSTRO_W: i32 = 48;
pub const MONSTRO_H: i32 = 40;
pub const MONSTRO_CHAO: i32 = 8;
pub const NPC_W: i32 = 16;
pub const NPC_H: i32 = 24;

/// Pixels de um quadro de monstro, relativos aos pés (W/2, H-8).
pub fn quadro_monstro(img: &Img) -> Quadro {
    let (fx, fy) = (img.w / 2, img.h - MONSTRO_CHAO);
    let mut out = Vec::new();
    for y in 0..img.h {
        for x in 0..img.w {
            if let Some(c) = img.cor(x, y) {
                let (dx, dy) = (x - fx, y - fy);
                if (-128..128).contains(&dx) && (-128..128).contains(&dy) {
                    out.push((dx as i8, dy as i8, c));
                }
            }
        }
    }
    out
}

/// Pixels de um quadro de NPC, na régua do gerador (x 0..7, pés em y = 0).
pub fn quadro_npc(img: &Img) -> Quadro {
    let (fx, fy) = (img.w / 2, img.h - 1);
    let mut out = Vec::new();
    for y in 0..img.h {
        for x in 0..img.w {
            if let Some(c) = img.cor(x, y) {
                let (dx, dy) = (x - fx + 4, y - fy);
                if (-128..128).contains(&dx) && (-128..128).contains(&dy) {
                    out.push((dx as i8, dy as i8, c));
                }
            }
        }
    }
    out
}

/// Linhas de um quadro do gato (a imagem inteira é o quadro).
pub fn linhas_gato(img: &Img) -> Vec<String> {
    (0..img.h)
        .map(|y| {
            // A largura da imagem é a largura do quadro (ela decide onde fica
            // o meio), então as colunas vazias da direita ficam.
            let s: Vec<u8> = (0..img.w).map(|x| letra_do_pixel(img.cor(x, y))).collect();
            String::from_utf8(s).unwrap()
        })
        .collect()
}

fn leak_str(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

/// Monta tudo a partir dos arquivos (caminho relativo → imagem).
pub fn montar(arq: &HashMap<String, Img>) -> Personagens {
    let mut avisos = Vec::new();

    // Gato: um quadro por arquivo, na ordem dos nomes.
    let mut nomes: Vec<&String> = arq
        .keys()
        .filter(|k| k.starts_with("gato/") && k.matches('/').count() == 1)
        .collect();
    nomes.sort();
    let mut gato = Vec::new();
    for k in nomes {
        let nome = &k["gato/".len()..k.len() - 4];
        let linhas: Vec<&'static str> = linhas_gato(&arq[k]).iter().map(|l| leak_str(l)).collect();
        gato.push((leak_str(nome), &*Box::leak(linhas.into_boxed_slice())));
    }

    // NPCs: npcs/<regiao>/<ponto>/<pose>.png (o ponto sem o "npc_").
    let mut npcs: HashMap<String, Vec<Quadro>> = HashMap::new();
    for (k, img) in arq {
        let Some(r) = k.strip_prefix("npcs/") else {
            continue;
        };
        let partes: Vec<&str> = r.trim_end_matches(".png").split('/').collect();
        let [regiao, ponto, pose] = partes[..] else {
            continue;
        };
        let Some(i) = NPC_POSES.iter().position(|p| *p == pose) else {
            avisos.push(format!(
                "{k}: pose desconhecida (use {})",
                NPC_POSES.join(", ")
            ));
            continue;
        };
        let q = npcs
            .entry(format!("{regiao}/{ponto}"))
            .or_insert_with(|| vec![Vec::new(); NPC_POSES.len()]);
        q[i] = quadro_npc(img);
    }
    // Pose que falta repete a primeira.
    for q in npcs.values_mut() {
        let base = q
            .iter()
            .find(|v| !v.is_empty())
            .cloned()
            .unwrap_or_default();
        for v in q.iter_mut() {
            if v.is_empty() {
                *v = base.clone();
            }
        }
    }

    // Monstros.
    let monstros = crate::bestiario::montar(arq, &mut avisos);

    Personagens {
        gato,
        monstros,
        npcs,
        avisos,
    }
}

// --- De onde vêm os arquivos -------------------------------------------------

/// O que o build.rs empacotou (deflate de `empacotar`).
static EMBUTIDO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/personagens.bin"));

/// Lê o pacote do exe.
pub fn embutidos() -> HashMap<String, Img> {
    let raw = miniz_oxide::inflate::decompress_to_vec(EMBUTIDO).unwrap_or_default();
    desempacotar(&raw)
}

/// O contrário de `personagens_build::empacotar`.
pub fn desempacotar(b: &[u8]) -> HashMap<String, Img> {
    let mut out = HashMap::new();
    let mut i = 0usize;
    let mut take = |n: usize| -> Option<&[u8]> {
        let s = b.get(i..i + n)?;
        i += n;
        Some(s)
    };
    let Some(n) = take(4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])) else {
        return out;
    };
    for _ in 0..n {
        let Some(l) = take(2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize) else {
            break;
        };
        let Some(nome) = take(l).map(|s| String::from_utf8_lossy(s).into_owned()) else {
            break;
        };
        let Some(wh) = take(4).map(|s| s.to_vec()) else {
            break;
        };
        let w = u16::from_le_bytes([wh[0], wh[1]]) as i32;
        let h = u16::from_le_bytes([wh[2], wh[3]]) as i32;
        let Some(rgba) = take((w * h * 4) as usize).map(|s| s.to_vec()) else {
            break;
        };
        out.insert(nome, Img { w, h, rgba });
    }
    out
}

static ATUAL: AtomicPtr<Personagens> = AtomicPtr::new(std::ptr::null_mut());
static GERACAO: AtomicU32 = AtomicU32::new(0);

/// Os personagens em uso (os do exe, ou os da pasta no exe de teste).
pub fn get() -> &'static Personagens {
    let p = ATUAL.load(Ordering::Acquire);
    if !p.is_null() {
        // Nunca é liberado: cada recarga do exe de teste vaza a anterior.
        return unsafe { &*p };
    }
    let novo = Box::into_raw(Box::new(carregar()));
    match ATUAL.compare_exchange(
        std::ptr::null_mut(),
        novo,
        Ordering::AcqRel,
        Ordering::Acquire,
    ) {
        Ok(_) => unsafe { &*novo },
        Err(outro) => unsafe { &*outro },
    }
}

/// Muda a cada recarga (para quem guarda coisas montadas a partir daqui).
pub fn geracao() -> u32 {
    GERACAO.load(Ordering::Acquire)
}

fn carregar() -> Personagens {
    #[allow(unused_mut)]
    let mut arq = embutidos();
    #[cfg(feature = "personagens-ao-vivo")]
    let mut erros = Vec::new();
    #[cfg(feature = "personagens-ao-vivo")]
    if let Some(dir) = ao_vivo::pasta() {
        let (imgs, e) = leitor::ler_pasta(&dir);
        erros = e;
        for (k, p) in imgs {
            arq.insert(
                k,
                Img {
                    w: p.w as i32,
                    h: p.h as i32,
                    rgba: p.rgba,
                },
            );
        }
    }
    #[allow(unused_mut)]
    let mut p = montar(&arq);
    #[cfg(feature = "personagens-ao-vivo")]
    p.avisos.extend(erros);
    p
}

/// Quadros de um NPC desenhado ("regiao/ponto"), se a pasta tem.
pub fn npc(chave: &str) -> Option<&'static [Quadro]> {
    get().npcs.get(chave).map(|v| v.as_slice())
}

/// Exe de teste: liga (uma vez) a thread que olha a pasta e recarrega
/// quando algo muda. No exe normal não faz nada. Sempre devolve `false`.
pub fn vigiar() -> bool {
    #[cfg(feature = "personagens-ao-vivo")]
    {
        ao_vivo::vigiar()
    }
    #[cfg(not(feature = "personagens-ao-vivo"))]
    {
        false
    }
}

#[cfg(feature = "personagens-ao-vivo")]
#[allow(dead_code)]
#[path = "../personagens_build.rs"]
mod leitor;

#[cfg(feature = "personagens-ao-vivo")]
pub mod ao_vivo {
    use super::leitor;

    use std::path::PathBuf;
    use std::sync::atomic::Ordering;
    use std::sync::Mutex;
    use std::sync::Once;
    use std::time::{Duration, SystemTime};

    /// A pasta: `PRISMO_PERSONAGENS`, ou `personagens` ao lado do exe ou
    /// umas pastas acima (o exe de teste fica em release/nativo).
    pub fn pasta() -> Option<PathBuf> {
        if let Some(d) = std::env::var_os("PRISMO_PERSONAGENS") {
            return Some(PathBuf::from(d));
        }
        let exe = std::env::current_exe().ok()?;
        let mut dir = exe.parent()?.to_path_buf();
        for _ in 0..5 {
            let c = dir.join("personagens");
            if c.join("gato").is_dir() {
                return Some(c);
            }
            dir = dir.parent()?.to_path_buf();
        }
        None
    }

    /// Quantos arquivos e a data do mais novo.
    fn marca() -> Option<(usize, SystemTime)> {
        let dir = pasta()?;
        let fs = leitor::arquivos(&dir);
        let mut novo = SystemTime::UNIX_EPOCH;
        for (_, p) in &fs {
            if let Ok(t) = std::fs::metadata(p).and_then(|m| m.modified()) {
                novo = novo.max(t);
            }
        }
        Some((fs.len(), novo))
    }

    /// Olha a pasta e recarrega se algo mudou (devolve se recarregou).
    fn olhar(visto: &mut Option<(usize, SystemTime)>) -> bool {
        let m = marca();
        if m == *visto {
            return false;
        }
        *visto = m;
        let novo = Box::into_raw(Box::new(super::carregar()));
        for a in unsafe { &(*novo).avisos } {
            eprintln!("personagens: {a}");
        }
        super::ATUAL.store(novo, Ordering::Release);
        super::GERACAO.fetch_add(1, Ordering::AcqRel);
        true
    }

    /// Olhar milhares de arquivos leva um tempinho (bem mais no Windows),
    /// então quem olha a pasta é uma thread à parte, uma vez por segundo:
    /// o jogo só troca o ponteiro quando ela termina de montar tudo.
    pub fn vigiar() -> bool {
        static INICIO: Once = Once::new();
        INICIO.call_once(|| {
            let _ = std::thread::Builder::new()
                .name("personagens".into())
                .spawn(|| {
                    let mut visto = marca();
                    loop {
                        std::thread::sleep(Duration::from_secs(1));
                        olhar(&mut visto);
                    }
                });
        });
        false
    }

    /// Para os testes: olha a pasta agora, nesta thread.
    pub fn olhar_agora() -> bool {
        static VISTO: Mutex<Option<Option<(usize, SystemTime)>>> = Mutex::new(None);
        let mut v = VISTO.lock().unwrap();
        match v.as_mut() {
            Some(visto) => olhar(visto),
            None => {
                *v = Some(marca());
                false
            }
        }
    }
}
