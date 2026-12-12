//! Desenho esquemático dos mouses (posição de cada botão), como dado e não como código de tela.
//! Mesmo formato do teclado (`salamandra-driver-k500`, `layout.rs`): `matrix` é o índice do
//! botão (0 a 19) e `label` o texto fixo do botão. Modelo novo: criar o JSON e listá-lo em [`ALL`].

/// Redragon M901-1 Perdition 2.
pub const M901_1: &str = include_str!("../layouts/m901-1.json");

/// Todos os desenhos conhecidos: `(id do modelo, json)`.
pub const ALL: [(&str, &str); 1] = [("m901-1", M901_1)];

/// JSON do desenho de um modelo, se existir.
pub fn find(id: &str) -> Option<&'static str> {
    ALL.iter().find(|(i, _)| *i == id).map(|(_, j)| *j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_id_and_rejects_unknown() {
        assert!(find("m901-1").is_some());
        assert!(find("nada").is_none());
    }

    #[test]
    fn every_layout_is_valid_and_matches_the_model() {
        for (id, json) in ALL {
            let v: serde_json::Value = serde_json::from_str(json).expect(id);
            assert_eq!(v["id"], id);
            let (w, h) = (v["width"].as_i64().unwrap(), v["height"].as_i64().unwrap());
            let spec = crate::spec::by_id(id).expect("modelo");
            let mut seen = std::collections::HashSet::new();
            for k in v["keys"].as_array().unwrap() {
                let n = |f: &str| k[f].as_i64().unwrap();
                assert!(seen.insert(n("matrix")), "{id}: botão repetido");
                assert!(
                    spec.buttons.contains(&(n("matrix") as usize)),
                    "{id}: botão que o modelo não tem"
                );
                assert!(n("x") >= 0 && n("y") >= 0 && n("x") + n("w") <= w && n("y") + n("h") <= h);
            }
            let boxes: Vec<[i64; 4]> = v["keys"]
                .as_array()
                .unwrap()
                .iter()
                .map(|k| ["x", "y", "w", "h"].map(|f| k[f].as_i64().unwrap()))
                .collect();
            for (i, a) in boxes.iter().enumerate() {
                for b in &boxes[i + 1..] {
                    let apart = a[0] + a[2] <= b[0]
                        || b[0] + b[2] <= a[0]
                        || a[1] + a[3] <= b[1]
                        || b[1] + b[3] <= a[1];
                    assert!(apart, "{id}: botões sobrepostos {a:?} e {b:?}");
                }
            }
            assert_eq!(
                seen.len(),
                spec.buttons.len(),
                "{id}: falta botão no desenho"
            );
        }
    }
}
