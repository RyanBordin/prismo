// Gerado por tools/monstros/exporta.py: não editar à mão.
// A arte fica em personagens/monstros/<pasta>/<animação><n>.png.

/// Ordem das animações e quantos quadros cada uma tem.
pub const ANIMS: [(&str, usize); 6] = [("parado", 6), ("anda", 8), ("prepara", 6), ("ataque", 6), ("dano", 3), ("morre", 8)];
pub const QUADROS_POR_MONSTRO: usize = 37;

/// Pasta (dentro de personagens/monstros), nome e região, na ordem do
/// `monstros::Kind`.
pub const INFO: [(&str, &str, &str); 33] = [
    ("floresta/gosma-musgo", "Gosma-musgo", "Floresta"),
    ("floresta/cogumelo-bufao", "Cogumelo-bufão", "Floresta"),
    ("floresta/javali-espinho", "Javali-espinho", "Floresta"),
    ("floresta/gralha", "Gralha", "Floresta"),
    ("praia/caranguejo", "Caranguejo", "Praia"),
    ("praia/eremita", "Eremita", "Praia"),
    ("praia/agua-viva", "Água-viva", "Praia"),
    ("praia/gaivota", "Gaivota", "Praia"),
    ("pantano/sapo-lodo", "Sapo-lodo", "Pântano"),
    ("pantano/afogado", "Afogado", "Pântano"),
    ("pantano/fogo-fatuo", "Fogo-fátuo", "Pântano"),
    ("pantano/sanguessuga", "Sanguessuga", "Pântano"),
    ("deserto/escorpiao", "Escorpião", "Deserto"),
    ("deserto/cobra-areia", "Cobra-areia", "Deserto"),
    ("deserto/besouro-bola", "Besouro-bola", "Deserto"),
    ("deserto/mumia", "Múmia", "Deserto"),
    ("caverna/morcego", "Morcego", "Caverna"),
    ("caverna/esqueleto", "Esqueleto", "Caverna"),
    ("caverna/aranha", "Aranha", "Caverna"),
    ("caverna/golem-de-cristal", "Golem de cristal", "Caverna"),
    ("floresta/seixo-riacho", "seixo_riacho", "Floresta"),
    ("praia/seixo-praia", "seixo_praia", "Praia"),
    ("pantano/seixo-lodo", "seixo_lodo", "Pântano"),
    ("deserto/seixo-oasis", "seixo_oasis", "Deserto"),
    ("caverna/seixo-gruta", "seixo_gruta", "Caverna"),
    ("rivera/seixo-rivera", "seixo_rivera", "Rivera"),
    ("jardim/seixo-lago", "seixo_lago", "Jardim"),
    ("esgoto/rato", "Rato", "Esgoto"),
    ("esgoto/ratazana", "Ratazana", "Esgoto"),
    ("esgoto/barata", "Barata", "Esgoto"),
    ("esgoto/gosma-do-esgoto", "Gosma do esgoto", "Esgoto"),
    ("pantano/sapo-mago", "Sapo mago", "Pântano"),
    ("pantano/sapo-arquimago", "Sapo arquimago", "Pântano"),
];
