//! Organização de janelas, no estilo dos gerenciadores em mosaico. Só contas:
//! recebe retângulos (origem no alto à esquerda) e devolve onde cada um vai.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowCommand {
    /// Passa o foco para a janela daquele lado.
    Focus(Side),
    /// Troca de lugar com a vizinha; sem vizinha, ocupa aquela metade.
    Move(Side),
    Wider,
    Narrower,
    Taller,
    Shorter,
    Maximize,
    /// Liga ou desliga a tela cheia do macOS (a janela ganha o próprio Space).
    Fullscreen,
    Center,
    NextScreen,
    PrevScreen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Parte da tela que cada passo de redimensionar acrescenta ou tira.
const STEP: f64 = 0.05;
const MIN: f64 = 0.2;

impl Rect {
    fn center(self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    fn overlap(self, other: Self) -> f64 {
        let w = (self.x + self.w).min(other.x + other.w) - self.x.max(other.x);
        let h = (self.y + self.h).min(other.y + other.h) - self.y.max(other.y);
        w.max(0.0) * h.max(0.0)
    }

    fn half(self, side: Side) -> Self {
        let (w, h) = (self.w / 2.0, self.h / 2.0);
        match side {
            Side::Left => Self { w, ..self },
            Side::Right => Self {
                x: self.x + w,
                w,
                ..self
            },
            Side::Up => Self { h, ..self },
            Side::Down => Self {
                y: self.y + h,
                h,
                ..self
            },
        }
    }
}

/// Janelas candidatas de `from` naquele lado, da mais próxima para a mais longe.
/// Conta o centro: janela sobreposta, mas deslocada para o lado, também vale
/// (senão o foco emperra em quem fica por cima de outra). Janela com o mesmo
/// centro (a própria, ou empilhada) nunca é candidata. A candidata precisa estar
/// mais à frente do que ao lado, ou dividir linhas (colunas) com `from`.
pub fn neighbors(from: Rect, others: &[Rect], side: Side) -> Vec<usize> {
    let (cx, cy) = from.center();
    let mut found: Vec<(usize, f64)> = others
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let (x, y) = o.center();
            let (ahead, aside, shares) = match side {
                Side::Left => (cx - x, (y - cy).abs(), spans(from.y, from.h, o.y, o.h)),
                Side::Right => (x - cx, (y - cy).abs(), spans(from.y, from.h, o.y, o.h)),
                Side::Up => (cy - y, (x - cx).abs(), spans(from.x, from.w, o.x, o.w)),
                Side::Down => (y - cy, (x - cx).abs(), spans(from.x, from.w, o.x, o.w)),
            };
            (ahead > 1.0 && (shares || aside <= ahead)).then_some((i, ahead + aside * 2.0))
        })
        .collect();
    found.sort_by(|a, b| a.1.total_cmp(&b.1));
    found.into_iter().map(|(i, _)| i).collect()
}

/// A mais próxima de [`neighbors`].
pub fn neighbor(from: Rect, others: &[Rect], side: Side) -> Option<usize> {
    neighbors(from, others, side).first().copied()
}

/// Os dois trechos (início e tamanho) se cruzam.
fn spans(a: f64, a_len: f64, b: f64, b_len: f64) -> bool {
    a.max(b) < (a + a_len).min(b + b_len)
}

/// Quais janelas aparecem de fato. `rects` vem da frente para trás: uma janela
/// só conta se uma parte razoável dela não está coberta pelas que vêm antes.
pub fn visible(rects: &[Rect]) -> Vec<bool> {
    const GRID: usize = 6;
    let covered = |x: f64, y: f64, above: &[Rect]| {
        above
            .iter()
            .any(|r| x > r.x && x < r.x + r.w && y > r.y && y < r.y + r.h)
    };
    rects
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let free = (0..GRID * GRID)
                .filter(|n| {
                    let x = r.x + r.w * ((n % GRID) as f64 + 0.5) / GRID as f64;
                    let y = r.y + r.h * ((n / GRID) as f64 + 0.5) / GRID as f64;
                    !covered(x, y, &rects[..i])
                })
                .count();
            // Menos de um quarto à mostra: para quem olha, está escondida.
            free * 4 >= GRID * GRID
        })
        .collect()
}

/// A tela onde está a maior parte da janela.
pub fn screen_of(window: Rect, screens: &[Rect]) -> Option<usize> {
    (0..screens.len()).max_by(|&a, &b| {
        window
            .overlap(screens[a])
            .total_cmp(&window.overlap(screens[b]))
    })
}

/// Novo lugar da janela. `None` para comandos que não a movem sozinha.
pub fn place(command: WindowCommand, window: Rect, screens: &[Rect]) -> Option<Rect> {
    let at = screen_of(window, screens)?;
    let screen = screens[at];
    let resize = |dw: f64, dh: f64| {
        let w = (window.w + dw * screen.w).clamp(screen.w * MIN, screen.w);
        let h = (window.h + dh * screen.h).clamp(screen.h * MIN, screen.h);
        // Cresce pelo centro e não sai da tela.
        Rect {
            x: (window.x - (w - window.w) / 2.0).clamp(screen.x, screen.x + screen.w - w),
            y: (window.y - (h - window.h) / 2.0).clamp(screen.y, screen.y + screen.h - h),
            w,
            h,
        }
    };
    Some(match command {
        WindowCommand::Focus(_) | WindowCommand::Fullscreen => return None,
        WindowCommand::Move(side) => screen.half(side),
        WindowCommand::Wider => resize(STEP, 0.0),
        WindowCommand::Narrower => resize(-STEP, 0.0),
        WindowCommand::Taller => resize(0.0, STEP),
        WindowCommand::Shorter => resize(0.0, -STEP),
        WindowCommand::Maximize => screen,
        WindowCommand::Center => Rect {
            x: screen.x + (screen.w - window.w) / 2.0,
            y: screen.y + (screen.h - window.h) / 2.0,
            ..window
        },
        WindowCommand::NextScreen | WindowCommand::PrevScreen => {
            let step = if command == WindowCommand::NextScreen {
                1
            } else {
                screens.len() - 1
            };
            let next = screens[(at + step) % screens.len()];
            // Mantém a posição e o tamanho proporcionais.
            let (sx, sy) = (next.w / screen.w, next.h / screen.h);
            Rect {
                x: next.x + (window.x - screen.x) * sx,
                y: next.y + (window.y - screen.y) * sy,
                w: window.w * sx,
                h: window.h * sy,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn overlapping_windows_are_reachable_but_stacked_ones_are_not() {
        let from = rect(0.0, 0.0, 600.0, 800.0);
        // Cobre metade de `from`, com o centro à direita: alcançável.
        let over = rect(400.0, 100.0, 600.0, 600.0);
        // Mesmo centro (empilhada): nunca.
        let stacked = rect(100.0, 100.0, 400.0, 600.0);
        let others = [from, over, stacked];
        assert_eq!(neighbors(from, &others, Side::Right), vec![1]);
        assert!(neighbors(from, &others, Side::Left).is_empty());
    }

    #[test]
    fn a_window_mostly_above_is_not_to_the_left_and_candidates_come_in_order() {
        let from = rect(500.0, 500.0, 300.0, 300.0);
        let above = rect(490.0, 0.0, 300.0, 300.0);
        let near = rect(100.0, 500.0, 300.0, 300.0);
        let far = rect(-300.0, 500.0, 300.0, 300.0);
        let others = [far, above, near];
        assert_eq!(neighbors(from, &others, Side::Left), vec![2, 0]);
        assert_eq!(neighbors(from, &others, Side::Up), vec![1]);
    }

    #[test]
    fn finds_the_neighbor_on_each_side_and_ignores_stacked_windows() {
        let from = rect(0.0, 0.0, 500.0, 800.0);
        let others = [from, rect(500.0, 0.0, 500.0, 800.0)];
        assert_eq!(neighbor(from, &others, Side::Right), Some(1));
        assert_eq!(neighbor(from, &others, Side::Left), None);
        assert_eq!(neighbor(from, &others, Side::Down), None);
    }

    #[test]
    fn halves_maximize_and_resize_stay_inside_the_screen() {
        let screens = [rect(0.0, 25.0, 1000.0, 775.0)];
        let window = rect(100.0, 100.0, 400.0, 300.0);
        let at = |c| place(c, window, &screens).unwrap();
        assert_eq!(
            at(WindowCommand::Move(Side::Right)),
            rect(500.0, 25.0, 500.0, 775.0)
        );
        assert_eq!(at(WindowCommand::Maximize), screens[0]);
        // Tela cheia é do sistema, não uma conta de retângulo.
        assert_eq!(place(WindowCommand::Fullscreen, window, &screens), None);
        assert_eq!(at(WindowCommand::Wider).w, 450.0);
        let full = place(WindowCommand::Wider, screens[0], &screens).unwrap();
        assert_eq!(full, screens[0]);
        assert_eq!(
            place(WindowCommand::Focus(Side::Left), window, &screens),
            None
        );
    }

    #[test]
    fn windows_hidden_behind_others_are_not_visible() {
        let front = rect(0.0, 0.0, 1000.0, 800.0);
        let behind = rect(100.0, 100.0, 300.0, 300.0);
        let side = rect(900.0, 0.0, 500.0, 800.0);
        // `behind` está toda sob `front`; `side` aparece em quase toda a área.
        assert_eq!(visible(&[front, behind, side]), [true, false, true]);
        assert_eq!(visible(&[]), Vec::<bool>::new());
    }

    #[test]
    fn next_screen_keeps_proportions() {
        let screens = [
            rect(0.0, 0.0, 1000.0, 800.0),
            rect(1000.0, 0.0, 2000.0, 1600.0),
        ];
        let window = rect(0.0, 0.0, 500.0, 800.0);
        assert_eq!(
            place(WindowCommand::NextScreen, window, &screens),
            Some(rect(1000.0, 0.0, 1000.0, 1600.0))
        );
        // Voltar leva a janela de volta, com as proporções da tela de origem.
        assert_eq!(
            place(
                WindowCommand::PrevScreen,
                rect(1000.0, 0.0, 1000.0, 1600.0),
                &screens
            ),
            Some(rect(0.0, 0.0, 500.0, 800.0))
        );
    }
}
