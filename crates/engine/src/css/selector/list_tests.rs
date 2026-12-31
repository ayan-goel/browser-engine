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
        (":is(#x .pick,.pick)", "a.pick", true),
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
fn nesting_is_bounded_and_a_deeper_arm_is_not_a_match() {
    for depth in 7..=9 {
        let chain = format!("{}p{}", ":is(".repeat(depth), ")".repeat(depth));
        let source = format!("<style>{chain}{{width:7px}}</style><p id=x>");
        let hit = style(&source, "x").width() == Length::Px(7.);
        assert_eq!(hit, depth <= 8);
    }
}

#[test]
fn negation_never_inverts_a_partially_understood_predicate() {
    for bad in [
        ":not(:not(a, :bad))",
        ":not(::before)",
        ":not()",
        ":not([data]?)",
        ":not( > a )",
    ] {
        admission(bad, false);
    }
}
