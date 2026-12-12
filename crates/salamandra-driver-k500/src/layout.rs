//! Desenho físico dos dispositivos (posição de cada tecla), como dado e não como código de tela.
//!
//! Cada modelo tem um JSON em `layouts/` com este formato (grade livre `width` x `height`):
//! `{ id, name, width, height, groups, leds, source, keys: [{ matrix, led, x, y, w, h }] }`.
//! Uma tecla pode ter `layer` (ex.: `"fn"`, sem LED: `led` = -1) e `label` (texto fixo da tecla). `default` é a função de fábrica (nome como em `keys::describe`).
//! `matrix` é o índice da matriz de teclas, `led` o número do LED no modo jogo, `groups` e
//! `leds` o tamanho do buffer de luz por tecla. Para somar um modelo: criar o JSON e listá-lo
//! em [`ALL`]; a tela não muda.

/// Machenike K500-B94.
pub const K500_B94: &str = include_str!("../layouts/k500-b94.json");

/// Todos os desenhos conhecidos: `(id, json)`.
pub const ALL: [(&str, &str); 1] = [("k500-b94", K500_B94)];

/// JSON do desenho de um modelo, se existir.
pub fn find(id: &str) -> Option<&'static str> {
    ALL.iter().find(|(i, _)| *i == id).map(|(_, j)| *j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_id_and_rejects_unknown() {
        assert!(find("k500-b94").unwrap().contains("\"keys\""));
        assert!(find("nada").is_none());
    }

    #[test]
    fn every_layout_is_valid() {
        for (id, json) in ALL {
            let v: serde_json::Value = serde_json::from_str(json).expect(id);
            assert_eq!(v["id"], id);
            let (w, h) = (v["width"].as_i64().unwrap(), v["height"].as_i64().unwrap());
            let leds = v["leds"].as_i64().unwrap();
            let mut seen = std::collections::HashSet::new();
            for k in v["keys"].as_array().unwrap() {
                let n = |f: &str| k[f].as_i64().unwrap();
                assert!(
                    seen.insert(n("matrix")),
                    "{id}: matrix repetida {}",
                    n("matrix")
                );
                let on_layer = k.get("layer").is_some();
                assert!(
                    on_layer && n("led") == -1 || (0..leds).contains(&n("led")),
                    "{id}: led fora do buffer"
                );
                assert!(n("x") >= 0 && n("y") >= 0, "{id}: tecla fora da grade");
                assert!(
                    n("x") + n("w") <= w && n("y") + n("h") <= h,
                    "{id}: tecla fora da grade"
                );
            }
        }
    }

    #[test]
    fn every_default_is_a_known_function() {
        let v: serde_json::Value = serde_json::from_str(K500_B94).unwrap();
        for k in v["keys"].as_array().unwrap() {
            let d = k["default"].as_str().expect("default");
            let known = crate::keys::parse_usage(d).is_ok()
                || d.strip_prefix("media:")
                    .is_some_and(|n| crate::keys::parse_media(n).is_some())
                || d.starts_with("função")
                || d.starts_with("uso ");
            assert!(known, "default desconhecido: {d}");
        }
    }

    #[test]
    fn k500_matches_the_game_buffer_size() {
        let v: serde_json::Value = serde_json::from_str(K500_B94).unwrap();
        assert_eq!(v["groups"], crate::game::GROUPS);
        assert_eq!(v["leds"], crate::game::LEDS);
    }
}
