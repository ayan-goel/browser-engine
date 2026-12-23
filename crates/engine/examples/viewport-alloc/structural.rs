use super::*;

fn requests(rows: usize, selector: &str) -> Counts {
    let source = format!(
        "<style>li:{selector}{{color:red}}</style><ul>{}</ul>",
        "<li></li>".repeat(rows)
    );
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let (styles, counts) = measure(|| css::compute(&doc, &|_| None));
    assert_eq!(styles.len(), rows + 5);
    assert!(styles.values().all(|s| s.color != 0xff0000ff));
    counts
}

#[test]
fn sibling_position_allocations_depend_on_depth_only() {
    // Both rules reach every item and miss. Holding depth constant isolates
    // extra matching state from the ordinary traversal and style map.
    let extra = |rows| {
        let plain = requests(rows, "root");
        let positional = requests(rows, "only-child");
        println!("{rows} siblings ordinary={plain:?} structural={positional:?}");
        (
            positional.calls as i128 - plain.calls as i128,
            positional.bytes as i128 - plain.bytes as i128,
        )
    };
    assert_eq!(extra(8), extra(8192));
}
