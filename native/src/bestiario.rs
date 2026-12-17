//! A arte dos monstros: os PNGs de personagens/monstros (um por quadro,
//! 48x40, pés no pixel 24,32, olhando pra direita; 1 px da arte = 2 px do
//! mapa). A lista e a ordem saem de tools/monstros/exporta.py.

use crate::personagens::{quadro_monstro, Img, Quadro};
use std::collections::HashMap;

include!("bestiario_lista.rs");

/// Um monstro: nome, região, os quadros (na ordem de `ANIMS`) e meia
/// largura e altura do primeiro quadro andando (em pixels da arte).
pub struct Arte {
    pub nome: &'static str,
    pub regiao: &'static str,
    pub quadros: Vec<Quadro>,
    pub meia_largura: i32,
    pub altura: i32,
}

/// Nome do arquivo de cada quadro ("parado1", "anda3"...).
pub fn nomes_dos_quadros() -> Vec<String> {
    ANIMS
        .iter()
        .flat_map(|&(a, n)| (1..=n).map(move |i| format!("{a}{i}")))
        .collect()
}

/// Monta os monstros a partir dos PNGs. Quadro que falta fica vazio.
pub fn montar(arq: &HashMap<String, Img>, avisos: &mut Vec<String>) -> Vec<Arte> {
    let nomes = nomes_dos_quadros();
    INFO.iter()
        .map(|&(pasta, nome, regiao)| {
            let mut quadros = Vec::with_capacity(nomes.len());
            for q in &nomes {
                let k = format!("monstros/{pasta}/{q}.png");
                match arq.get(&k) {
                    Some(img) => quadros.push(quadro_monstro(img)),
                    None => {
                        avisos.push(format!("falta {k}"));
                        quadros.push(Vec::new());
                    }
                }
            }
            // Tamanho: o primeiro quadro andando.
            let anda = ANIMS[..1].iter().map(|a| a.1).sum::<usize>();
            let (mut x0, mut x1, mut y0) = (0i32, -1i32, 0i32);
            for &(x, y, _) in &quadros[anda] {
                x0 = x0.min(x as i32);
                x1 = x1.max(x as i32);
                y0 = y0.min(y as i32);
            }
            let (meia_largura, altura) = if quadros[anda].is_empty() {
                (6, 10)
            } else {
                ((-x0).max(x1 + 1), -y0 + 1)
            };
            Arte {
                nome,
                regiao,
                quadros,
                meia_largura,
                altura,
            }
        })
        .collect()
}

/// Os monstros em uso.
pub fn artes() -> &'static [Arte] {
    &crate::personagens::get().monstros
}
