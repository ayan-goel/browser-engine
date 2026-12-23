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

#[test]
fn nested_selector_lists_do_not_allocate_per_sibling() {
    // Both paths reject every item. Charge setup once and require the
    // same difference as sibling count grows at constant tree depth.
    let extra = |rows| {
        let plain = requests(rows, "root");
        let nested = requests(rows, "is(:where(:only-child),:not(li),[hidden])");
        println!("{rows} siblings nested={nested:?}");
        (
            nested.calls as i128 - plain.calls as i128,
            nested.bytes as i128 - plain.bytes as i128,
        )
    };
    assert_eq!(extra(8), extra(8192));
}

#[test]
fn media_queries_add_sheet_work_only() {
    // Hold traversal and winning declarations fixed. Extra requests from
    // parsing a matched block must stay constant as the item count grows.
    let extra = |rows| {
        let source = format!(
            "<link rel=stylesheet href=theme><ul>{}</ul>",
            "<li></li>".repeat(rows)
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let plain = "li{color:red}";
        let nested = "@media screen{@media (min-width:320px){li{color:red}}}";
        let (baseline, ordinary) = measure(|| css::compute(&doc, &|_| Some(plain)));
        let sample = |sheet| {
            measure(|| {
                css::compute_for_width(&doc, &|_| Some(sheet), css::InlinePolicy::default(), 320.)
            })
        };
        let ((same, dependent), direct) = sample(plain);
        assert!(!dependent);
        assert_eq!(ordinary, direct);
        assert_eq!(baseline, same);
        let ((matched, dependent), media) = sample(nested);
        assert!(dependent);
        assert_eq!(baseline, matched);
        println!("{rows} items direct={direct:?} media={media:?}");
        (media.calls - direct.calls, media.bytes - direct.bytes)
    };
    assert_eq!(extra(8), extra(8192));
}

#[test]
fn candidate_and_match_storage_do_not_scale_with_matching_siblings() {
    let extra = |rows| {
        let source = format!(
            "<link rel=stylesheet href=theme><ul>{}</ul>",
            "<li class='item item' id=entry></li>".repeat(rows)
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let sample = |sheet| measure(|| css::compute(&doc, &|_| Some(sheet)));
        let (_, empty) = sample("");
        let (styled, matched) =
            sample("li{color:blue}.item{color:green} #entry,.item{color:red} .item{color:blue}");
        assert_eq!(
            styled.values().filter(|s| s.color == 0xff0000ff).count(),
            rows
        );
        println!("{rows} items empty={empty:?} matched={matched:?}");
        // Subtract traversal and the result map on the same tree. A fixed
        // sheet and identical matches should pay for temporary buffers once.
        (matched.calls - empty.calls, matched.bytes - empty.bytes)
    };
    assert_eq!(extra(8), extra(8192));
}
