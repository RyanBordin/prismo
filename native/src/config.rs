// Configuração do gato, no mesmo arquivo JSON da versão antiga (Electron):
// %APPDATA%\Prismo\prismo-config.json. Assim quem atualiza não perde
// cor, tamanho e energia. Um leitor de JSON mínimo, só para esse objeto raso.

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub color: String,
    pub scale: u32,
    pub climb: bool,
    pub hide_fullscreen: bool,
    pub energy: u8,
    /// Energia Automática: acompanha o uso do computador (padrão).
    pub energy_auto: bool,
    pub lock_display: Option<u64>,
    /// "simples" (os quadros de '#') ou "detalhada" (o pacote de gatos).
    pub skin: String,
    /// Prateleiras: canto de cima à esquerda de cada uma, em pixels da tela.
    pub shelves: Vec<(i32, i32)>,
    /// O nome do gato (aparece no menu).
    pub name: String,
    /// A casinha abre em tela cheia.
    pub house_full: bool,
    /// Volume da música e dos efeitos, de 0 (desligado) a 4.
    pub musica: u8,
    pub efeitos: u8,
    /// Teclas e botões de cada ação (salvas como o texto de
    /// `Controles::to_text`).
    pub controles: crate::controles::Controles,
    /// Período do dia preso pelo menu (índice em tempo::PERIODOS; 0 = hora
    /// do PC).
    pub periodo: usize,
}

/// Um nome que cabe no arquivo e na fonte: sem aspas nem barra, até 14
/// letras.
pub fn clean_name(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '"' | '\\') && !c.is_control())
        .take(14)
        .collect()
}

impl Default for Config {
    fn default() -> Self {
        Config {
            color: "laranja".into(),
            scale: 4,
            climb: true,
            hide_fullscreen: true,
            energy: 5,
            energy_auto: true,
            lock_display: None,
            skin: "detalhada".into(),
            shelves: Vec::new(),
            name: "Prismo".into(),
            house_full: false,
            musica: 3,
            efeitos: 4,
            controles: Default::default(),
            periodo: 0,
        }
    }
}

/// Pelagens: id, nome no menu e a cor na skin simples. Todas existem nas
/// duas skins. São as 7 cores do arco-íris, na ordem dele (decisão do Ryan,
/// 18/12): o 7 é o número do jogo (7 gatos, 7 vidas, a gema de 7 lados).
pub const COLORS: [(&str, &str, u32); 7] = [
    ("vermelho", "Vermelho", 0xd9534a),
    ("laranja", "Laranja", 0xe8893f),
    ("amarelo", "Amarelo", 0xf2b84b),
    ("verde", "Verde", 0x6cbf6a),
    ("azul", "Azul", 0x5b9be0),
    ("anil", "Anil", 0x34397e),
    ("violeta", "Violeta", 0xa06ad8),
];

/// A pelagem de quem nunca escolheu (e de um save com cor que não existe).
pub const COR_PADRAO: &str = "laranja";

/// As pelagens de antes do arco-íris (8 gatos) viram a cor nova que ficou
/// com a mesma classe. A tricolor (arqueiro) saiu: vira o laranja.
pub fn cor_nova(cor: &str) -> &str {
    match cor {
        "cinza" => "azul",
        "preto" => "anil",
        "branco" => "verde",
        "creme" => "vermelho",
        "roxo" => "violeta",
        "tricolor" => "laranja",
        c => c,
    }
}

pub const SKINS: [(&str, &str); 2] = [("simples", "Simples"), ("detalhada", "Detalhada")];

pub const SIZES: [(u32, &str); 4] = [(3, "Pequeno"), (4, "Médio"), (5, "Grande"), (6, "Enorme")];

impl Config {
    pub fn rgb(&self) -> u32 {
        COLORS
            .iter()
            .find(|c| c.0 == self.color)
            .or_else(|| COLORS.iter().find(|c| c.0 == COR_PADRAO))
            .unwrap_or(&COLORS[0])
            .2
    }

    /// Paleta da skin simples: fundo e as duas manchas (hoje nenhuma
    /// pelagem tem mancha: as três são a mesma cor).
    pub fn simple_pal(&self) -> [u32; 3] {
        let c = self.rgb();
        [c, c, c]
    }

    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for (k, v) in parse_flat(text) {
            match (k.as_str(), v) {
                ("color", Val::Str(s)) if COLORS.iter().any(|c| c.0 == cor_nova(&s)) => {
                    c.color = cor_nova(&s).into()
                }
                ("scale", Val::Num(n)) if (1.0..=12.0).contains(&n) => c.scale = n as u32,
                ("climb", Val::Bool(b)) => c.climb = b,
                ("hideFullscreen", Val::Bool(b)) => c.hide_fullscreen = b,
                ("energy", Val::Num(n)) if (1.0..=5.0).contains(&n) => c.energy = n as u8,
                ("energyAuto", Val::Bool(b)) => c.energy_auto = b,
                ("lockDisplay", Val::Num(n)) if n >= 0.0 => c.lock_display = Some(n as u64),
                ("skin", Val::Str(s)) if SKINS.iter().any(|k| k.0 == s) => c.skin = s,
                ("shelves", Val::Str(s)) => c.shelves = parse_points(&s),
                ("name", Val::Str(s)) if !clean_name(&s).trim().is_empty() => {
                    c.name = clean_name(&s)
                }
                ("houseFull", Val::Bool(b)) => c.house_full = b,
                ("musica", Val::Num(n)) if (0.0..=4.0).contains(&n) => c.musica = n as u8,
                ("efeitos", Val::Num(n)) if (0.0..=4.0).contains(&n) => c.efeitos = n as u8,
                ("controles", Val::Str(s)) => {
                    c.controles = crate::controles::Controles::from_text(&s)
                }
                ("periodo", Val::Str(s)) => {
                    c.periodo = crate::tempo::periodo_do_id(&s).unwrap_or(0)
                }
                _ => {}
            }
        }
        c
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"color\": \"{}\",\n  \"scale\": {},\n  \"climb\": {},\n  \"hideFullscreen\": {},\n  \"energy\": {},\n  \"energyAuto\": {},\n  \"lockDisplay\": {},\n  \"skin\": \"{}\",\n  \"shelves\": \"{}\",\n  \"name\": \"{}\",\n  \"houseFull\": {},\n  \"musica\": {},\n  \"efeitos\": {},\n  \"controles\": \"{}\",\n  \"periodo\": \"{}\"\n}}\n",
            self.color,
            self.scale,
            self.climb,
            self.hide_fullscreen,
            self.energy,
            self.energy_auto,
            self.lock_display.map_or("null".to_string(), |v| v.to_string()),
            self.skin,
            self.shelves
                .iter()
                .map(|(x, y)| format!("{x},{y}"))
                .collect::<Vec<_>>()
                .join(";"),
            clean_name(&self.name),
            self.house_full,
            self.musica,
            self.efeitos,
            self.controles.to_text(),
            crate::tempo::PERIODOS[self.periodo % crate::tempo::PERIODOS.len()].0
        )
    }
}

/// "x,y;x,y" em lista de pontos (o que não entende, pula).
fn parse_points(s: &str) -> Vec<(i32, i32)> {
    s.split(';')
        .filter_map(|p| {
            let (x, y) = p.split_once(',')?;
            Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
        })
        .take(50)
        .collect()
}

#[derive(Debug, PartialEq)]
enum Val {
    Str(String),
    Num(f64),
    Bool(bool),
    Other,
}

/// Lê pares chave/valor de um objeto JSON raso. Ignora o que não entende.
fn parse_flat(text: &str) -> Vec<(String, Val)> {
    let mut out = Vec::new();
    let b: Vec<char> = text.chars().collect();
    let mut i = 0;
    let skip_ws = |i: &mut usize| {
        while *i < b.len()
            && (b[*i].is_whitespace() || b[*i] == ',' || b[*i] == '{' || b[*i] == '}')
        {
            *i += 1;
        }
    };
    let read_str = |i: &mut usize| -> String {
        let mut s = String::new();
        *i += 1;
        while *i < b.len() && b[*i] != '"' {
            if b[*i] == '\\' && *i + 1 < b.len() {
                *i += 1;
            }
            s.push(b[*i]);
            *i += 1;
        }
        *i += 1;
        s
    };
    loop {
        skip_ws(&mut i);
        if i >= b.len() || b[i] != '"' {
            break;
        }
        let key = read_str(&mut i);
        while i < b.len() && (b[i].is_whitespace() || b[i] == ':') {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let val = if b[i] == '"' {
            Val::Str(read_str(&mut i))
        } else {
            let start = i;
            while i < b.len() && !matches!(b[i], ',' | '}' | '\n' | '\r') {
                i += 1;
            }
            let raw: String = b[start..i].iter().collect();
            let raw = raw.trim();
            match raw {
                "true" => Val::Bool(true),
                "false" => Val::Bool(false),
                _ => raw.parse::<f64>().map(Val::Num).unwrap_or(Val::Other),
            }
        };
        out.push((key, val));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_o_arquivo_da_versao_antiga() {
        let c = Config::parse("{\n  \"color\": \"cinza\",\n  \"scale\": 5,\n  \"climb\": false,\n  \"hideFullscreen\": true,\n  \"energy\": 2,\n  \"lockDisplay\": null\n}");
        assert_eq!(
            c,
            Config {
                // O cinza (mago) de antes do arco-íris virou o azul.
                color: "azul".into(),
                scale: 5,
                climb: false,
                hide_fullscreen: true,
                energy: 2,
                energy_auto: true,
                lock_display: None,
                skin: "detalhada".into(),
                shelves: Vec::new(),
                name: "Prismo".into(),
                house_full: false,
                musica: 3,
                efeitos: 4,
                controles: Default::default(),
                periodo: 0,
            }
        );
    }

    #[test]
    fn pelagens_antigas_viram_as_do_arco_iris() {
        for (velha, nova) in [
            ("cinza", "azul"),
            ("preto", "anil"),
            ("branco", "verde"),
            ("creme", "vermelho"),
            ("roxo", "violeta"),
            ("tricolor", "laranja"),
            ("laranja", "laranja"),
            ("amarelo", "amarelo"),
        ] {
            let c = Config::parse(&format!("{{\"color\": \"{velha}\"}}"));
            assert_eq!(c.color, nova, "{velha}");
        }
        assert_eq!(Config::parse("{\"color\": \"rosa\"}").color, COR_PADRAO);
        assert_eq!(COLORS.len(), 7);
    }

    #[test]
    fn ida_e_volta() {
        let c = Config {
            lock_display: Some(123456789),
            energy: 3,
            energy_auto: false,
            skin: "simples".into(),
            color: "anil".into(),
            shelves: vec![(100, 800), (-1500, 320)],
            name: "Prisma Gatão".into(),
            house_full: true,
            musica: 1,
            efeitos: 0,
            periodo: 4,
            ..Default::default()
        };
        assert_eq!(Config::parse(&c.to_json()), c);
    }

    #[test]
    fn lixo_vira_padrao() {
        assert_eq!(Config::parse("nada"), Config::default());
        assert_eq!(
            Config::parse("{\"energy\": 99, \"color\": \"rosa\", \"skin\": \"enorme\"}"),
            Config::default()
        );
    }
}
