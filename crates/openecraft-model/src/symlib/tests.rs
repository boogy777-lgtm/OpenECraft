use super::*;
use crate::geom::CircularArc;

#[test]
fn circular_arcs_keep_their_geometry_in_a_symbol_library_round_trip() {
    let arc = CircularArc { c: p(2.0, -3.0), r: 8.0, start: 15.0, sweep: -240.0 };
    let library = SymbolLibrary {
        symbols: vec![UserSymbol {
            prims: vec![Prim::Arc { arc, color: Some([10, 20, 30]) }],
            ..Default::default()
        }],
    };
    let decoded: SymbolLibrary = serde_json::from_slice(&serde_json::to_vec(&library).unwrap()).unwrap();
    assert_eq!(decoded.symbols[0].prims, library.symbols[0].prims);
}
