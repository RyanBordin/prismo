// Lê a pasta `personagens/` (os sprites editáveis do gato, dos NPCs e dos
// monstros, um PNG por quadro). Usado pelo build.rs, que põe tudo dentro do
// exe, e pelo exe de teste, que lê a pasta na hora e recarrega quando um
// arquivo muda.
//
// O pacote guardado é simples: para cada arquivo, o caminho (com `/`), a
// largura, a altura e os pixels RGBA; tudo comprimido com deflate.

use std::path::{Path, PathBuf};

/// Uma imagem já em RGBA de 8 bits.
pub struct Png {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// Abre um PNG de qualquer tipo (paleta do Aseprite, RGB, RGBA, cinza,
/// 16 bits) e devolve RGBA de 8 bits.
pub fn ler_png(path: &Path) -> Result<Png, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut dec = png::Decoder::new(f);
    dec.set_transformations(
        png::Transformations::EXPAND | png::Transformations::ALPHA | png::Transformations::STRIP_16,
    );
    let mut r = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let ch = info.color_type.samples();
    let n = (info.width * info.height) as usize;
    let mut rgba = Vec::with_capacity(n * 4);
    for i in 0..n {
        let p = &buf[i * ch..i * ch + ch];
        match ch {
            4 => rgba.extend_from_slice(p),
            2 => rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]),
            3 => rgba.extend_from_slice(&[p[0], p[1], p[2], 255]),
            _ => rgba.extend_from_slice(&[p[0], p[0], p[0], 255]),
        }
    }
    Ok(Png {
        w: info.width,
        h: info.height,
        rgba,
    })
}

/// Todos os PNGs da pasta (e subpastas), com o caminho relativo em
/// com `/`, em ordem.
pub fn arquivos(raiz: &Path) -> Vec<(String, PathBuf)> {
    fn anda(raiz: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                anda(raiz, &p, out);
            } else if p
                .extension()
                .map_or(false, |x| x.eq_ignore_ascii_case("png"))
            {
                if let Ok(rel) = p.strip_prefix(raiz) {
                    let rel: Vec<String> = rel
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect();
                    // A extensão sempre em minúsculas (".PNG" também vale).
                    let r = rel.join("/");
                    out.push((format!("{}.png", &r[..r.len() - 4]), p));
                }
            }
        }
    }
    let mut out = Vec::new();
    anda(raiz, raiz, &mut out);
    out.sort();
    out
}

/// Lê a pasta inteira: (caminho, imagem). Arquivo que não abre vira aviso.
pub fn ler_pasta(raiz: &Path) -> (Vec<(String, Png)>, Vec<String>) {
    let mut ok = Vec::new();
    let mut erros = Vec::new();
    for (rel, p) in arquivos(raiz) {
        match ler_png(&p) {
            Ok(img) => ok.push((rel, img)),
            Err(e) => erros.push(format!("{rel}: {e}")),
        }
    }
    (ok, erros)
}

/// Junta as imagens no pacote (ainda sem comprimir).
pub fn empacotar(imgs: &[(String, Png)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(imgs.len() as u32).to_le_bytes());
    for (nome, img) in imgs {
        out.extend_from_slice(&(nome.len() as u16).to_le_bytes());
        out.extend_from_slice(nome.as_bytes());
        out.extend_from_slice(&(img.w as u16).to_le_bytes());
        out.extend_from_slice(&(img.h as u16).to_le_bytes());
        out.extend_from_slice(&img.rgba);
    }
    out
}
