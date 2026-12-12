//! Controle: o golpe vira para onde o analógico aponta (o esquerdo, o de
//! andar, quando o direito está solto), como o mouse.

use prismo::casa::{House, Input};
use prismo::classes::Classe;

fn casa() -> Option<House> {
    let mut h = House::new()?;
    h.set_manual(true);
    h.set_classe(Classe::Guerreiro);
    let (w, hh) = (h.room.data.w as f64, h.room.data.h as f64);
    h.put_cat(w * 0.45, hh * 0.6);
    Some(h)
}

fn solta(h: &mut House) {
    for _ in 0..150 {
        h.step(0.01, &Input::default());
    }
}

/// Bate com o analógico esquerdo apontando para (dx, dy).
fn bate(h: &mut House, dx: f64, dy: f64) {
    h.step(
        0.01,
        &Input {
            attack: true,
            dx,
            dy,
            look: Some((dx, dy)),
            pad: true,
            ..Default::default()
        },
    );
}

#[test]
fn golpe_vira_para_o_analogico() {
    let Some(mut h) = casa() else { return };
    // Olhando para a direita, empurra para a esquerda e bate: vira.
    h.cat.face = 1;
    bate(&mut h, -1.0, 0.0);
    assert_eq!(h.cat.face, -1);
    assert!(h.cat.atk_dir.0 < -0.9, "{:?}", h.cat.atk_dir);
    solta(&mut h);
    // Para baixo e para cima também (qualquer ângulo, como o mouse).
    bate(&mut h, 0.0, 1.0);
    assert!(h.cat.atk_dir.1 > 0.9, "{:?}", h.cat.atk_dir);
    solta(&mut h);
    bate(&mut h, 0.7, -0.7);
    assert!(h.cat.atk_dir.0 > 0.5 && h.cat.atk_dir.1 < -0.5, "{:?}", h.cat.atk_dir);
    assert_eq!(h.cat.face, 1);
}

#[test]
fn combo_muda_de_lado_no_meio() {
    let Some(mut h) = casa() else { return };
    h.cat.face = 1;
    bate(&mut h, 1.0, 0.0);
    // No meio do primeiro golpe, pede o segundo para a esquerda.
    for _ in 0..12 {
        h.step(0.01, &Input::default());
    }
    for _ in 0..40 {
        bate(&mut h, -1.0, 0.0);
        if h.cat.combo == 1 {
            break;
        }
    }
    assert_eq!(h.cat.combo, 1);
    assert_eq!(h.cat.face, -1);
    assert!(h.cat.atk_dir.0 < -0.9);
}

#[test]
fn sem_mexer_bate_para_onde_andou() {
    let Some(mut h) = casa() else { return };
    // Anda para baixo, solta o analógico e bate: o golpe sai para baixo.
    for _ in 0..20 {
        h.step(
            0.01,
            &Input {
                dy: 1.0,
                look: Some((0.0, 1.0)),
                pad: true,
                ..Default::default()
            },
        );
    }
    solta(&mut h);
    h.step(
        0.01,
        &Input {
            attack: true,
            pad: true,
            ..Default::default()
        },
    );
    assert!(h.cat.atk_dir.1 > 0.9, "{:?}", h.cat.atk_dir);
}
