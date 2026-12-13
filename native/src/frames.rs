// Quadros do gato: os PNGs de personagens/gato (um por quadro, editáveis no
// Aseprite). '#' é corpo, '.' é vazio e as letras são armas e coisas (veja
// `personagens::CORES_ARMA`). Todos olham para a direita; a última linha de
// cada quadro é o chão.

/// Todos os quadros: nome e linhas.
pub fn frames() -> &'static [(&'static str, &'static [&'static str])] {
    &crate::personagens::get().gato
}

/// As linhas de um quadro.
pub fn rows(name: &str) -> Option<&'static [&'static str]> {
    frames().iter().find(|f| f.0 == name).map(|f| f.1)
}

/// Quadro pendurado: linha do cangote (onde a mão segura).
pub const HANG_SCRUFF_ROW: i32 = 4;

/// Quantas linhas do quadro ficam abaixo do chão (na frente da borda da
/// janela). Os outros quadros terminam no chão.
pub const BELOW: &[(&str, i32)] = &[
    ("sit_a_edge", 4),
    ("sit_b_edge", 4),
    ("loaf_edge", 4),
    ("loaf2_edge", 4),
    ("sleep1_edge", 4),
    ("sleep2_edge", 4),
];
