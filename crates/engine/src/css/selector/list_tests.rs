use crate::css::{Length, tests::style};

#[test]
fn functional_specificity_uses_the_maximum_valid_arm_once() {
    for (earlier, later, wins) in [
        (":is(#absent,.pick)", "a.pick.pick", true),
        (":not(#absent,.skip)", "a.pick.pick", true),
        (":is(.pick,.pick)", "a.pick", false),
        (":where(#x)", "a", false),
        ("a:where(#x)", "a", false),
        (":is(#x?,.pick)", "a.pick", false),
        (":is(#x .pick,.pick)", "a.pick", false),
        (":is(:where(#x),a)", ".pick", false),
        (":not(:where(#absent))", "a", false),
        (":is(.pick,#missing):not(.skip)", "#x", true),
        (":where(a):is([id],:only-child)", "a.pick", false),
        ("a,:is(#absent,.skip)", ".pick", false),
        (":is(a,.skip),:where(#x)", ".pick", false),
        (":is(:not(#absent),.pick)", "a.pick", true),
        (":is(.pick,#absent)", "#x", false),
    ] {
        let source = format!(
            "<style>{earlier}{{width:5px}}{later}{{width:7px}}</style><a id=x class=pick></a>"
        );
        assert_eq!(
            style(&source, "x").width(),
            Length::Px(if wins { 5. } else { 7. }),
            "{earlier} vs {later}"
        );
    }
}

#[test]
fn importance_and_inline_order_still_apply_above_list_specificity() {
    let source = "<style>:is(#x#x){width:1px;height:2px!important}\
        :where(a){color:blue!important}</style>\
        <a id=x style='width:3px;height:4px!important;color:red'></a>";
    let link = style(source, "x");
    assert_eq!(link.width(), Length::Px(3.));
    assert_eq!(link.height(), Length::Px(4.));
    assert_eq!(link.color, 0x0000ffff);
}

fn admission(arm: &str, accepted: bool) {
    // The independent arm exposes whole-rule rejection even for a miss.
    for selector in [format!("p,{arm}"), format!("{arm},p")] {
        let source = format!("<style>{selector}{{width:7px}}p{{height:9px}}</style><p id=x>");
        let result = style(&source, "x");
        assert_eq!(
            result.width(),
            if accepted {
                Length::Px(7.)
            } else {
                Length::Auto
            },
            "{selector}"
        );
        assert_eq!(result.height(), Length::Px(9.));
    }
}

#[test]
fn nested_depth_and_raw_bytes_are_hard_limits_even_in_forgiving_lists() {
    for depth in 3..=5 {
        let chain = format!("{}a{}", ":is(p,".repeat(depth), ")".repeat(depth));
        admission(&chain, depth <= 4);
    }
    for bytes in 2047..=2049 {
        admission(
            &format!(":where(é{})", " ".repeat(bytes - 2)),
            bytes <= 2048,
        );
    }
}

#[test]
fn count_slots_and_tests_across_nesting_and_ancestors_but_reset_at_outer_commas() {
    for count in 31..=33 {
        let list = format!(":is(:where(p),{})", "?, ".repeat(count - 3));
        admission(&list, count <= 32);
    }
    let full = format!(":is({}p)", "a,".repeat(31));
    admission(&format!("{full},{full}"), true);
    admission(&format!("{full} > :where(p)"), false);
    for count in 15..=17 {
        for test in ["[id]", ":only-child"] {
            let list = format!("body{test} > :is(p, a{})", test.repeat(count - 1));
            admission(&list, count <= 16);
        }
    }
}

#[test]
fn negation_never_inverts_a_partially_understood_predicate() {
    for bad in [
        ":not(:is(:where(.x, :unknown),a))",
        ":not(:is(.x, [id*=x]))",
        ":not(:where(.x, :nth-child(1 of p)))",
        ":not(:is(#x,))",
        ":not(:is(.x, p>q))",
        ":not(:is(.x, :not(:bad)))",
        ":not(:not(a, :bad))",
        ":not(::before)",
        ":not([data]?)",
        r":not(.\78)",
        ":not( p/**/a )",
    ] {
        admission(bad, false);
    }
}
