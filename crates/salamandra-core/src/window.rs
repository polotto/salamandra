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

/// Janela vizinha de `from` naquele lado. Janelas empilhadas (que cobrem mais
/// da metade uma da outra) não contam como vizinhas.
pub fn neighbor(from: Rect, others: &[Rect], side: Side) -> Option<usize> {
    let (cx, cy) = from.center();
    others
        .iter()
        .enumerate()
        .filter(|(_, o)| from.overlap(**o) < (from.w * from.h).min(o.w * o.h) / 2.0)
        .filter_map(|(i, o)| {
            let (x, y) = o.center();
            let (ahead, aside) = match side {
                Side::Left => (cx - x, (y - cy).abs()),
                Side::Right => (x - cx, (y - cy).abs()),
                Side::Up => (cy - y, (x - cx).abs()),
                Side::Down => (y - cy, (x - cx).abs()),
            };
            (ahead > 1.0).then_some((i, ahead + aside * 2.0))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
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
        WindowCommand::NextScreen => {
            let next = screens[(at + 1) % screens.len()];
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
    }
}
