use super::{Length, declarations, rejected, style};

#[test]
fn root_specificity_case_and_computed_inheritance() {
    let page = r"<style>
        :ROOT {--R:20;--r:30;--b:var(--R);--unused:11}
        html {--R:120}
        :root > body p {color:rgb(var(--R) var(--r) var(--b))}
        p {--R:35 !important;--r:15}
        #x {--r:41;--R:9}
        :root {--r:34}
        </style><body><p id=x style='--R:2;--r:42;--b:unset'></p>
        <p id=y style='--R:5!important;--r:inherit'></p>";
    assert_eq!(style(page, "x").color, 0x232a14ff);
    assert_eq!(style(page, "y").color, 0x052214ff);
}

#[test]
fn references_resolve_after_cascade_and_preserve_units_and_math() {
    let page = r"<p id=x style='color:rgb(VAR(--pair) calc(var(--b)*2)/var(--a));
        --pair:var(--r) 20%;--b:calc(70 + sign(1em - 15px));
        --a:var(--missing, var(--other, 50%));--r:1;--r:11;
        background:var(--bg, rgb(4, 5, 6));font-size:14px;
        border:1px solid rgba(var(--missing,7,8,9), var(--a))'>";
    let x = style(page, "x");
    assert_eq!(x.color, 0x0b338a80);
    assert_eq!(x.background, 0x040506ff);
    assert_eq!(x.border_color, 0x07080980);
}

#[test]
fn missing_math_and_invalid_winners_use_unset_without_recascading() {
    for args in [
        "var(--r)",
        "var(--bad, 99)",
        "var(--blank, 99)",
        "var(--n)%",
        "var(--n)2",
        "calc(var(--r))",
        "calc(var(--n)em)",
        "calc(var(--n) + 1%)",
    ] {
        let css = format!("color:rgb({args} 2 3)");
        assert_eq!(declarations(&css).len(), 1, "{args}");
        let page = format!(
            "<div style='color:#123456'><a href=l id=x style='--n:5;--bad:blue;--blank:;
            color:green;{css};background:red;background:rgba(1,2,3,calc(var(--r)));
            border:4px solid blue;border:2px solid rgb({args} 2 3);width:73px'>"
        );
        let x = style(&page, "x");
        assert_eq!(x.color, 0x123456ff, "{args}");
        assert_eq!(x.background, 0, "{args}");
        assert_eq!(x.border_color, x.color);
        assert_eq!(x.border_width.top, 0.);
        assert_eq!(x.width(), Length::Px(73.));
    }
}

#[test]
fn invalid_references_are_rejected_before_the_cascade() {
    for v in [
        "var()",
        "var(--)",
        "var(foo, 1)",
        "var(--a --b)",
        "var(--a, var(b))",
        "var(--a, !)",
    ] {
        rejected(&format!("rgb({v} 2 3)"));
    }
}

#[test]
fn cycles_include_unused_fallbacks_but_exclude_inherited_and_downstream_values() {
    let page = "<body style='--seed:1;--self:5;--b:6;--absent:8'>
        <p id=x style='--self:var(--seed,var(--self));--a:var(--b,3);--b:var(--a,4);
        --other:var(--a,10);--absent:initial;
        color:rgb(var(--self,12) var(--b,13) var(--other));
        background:rgb(var(--absent,14) var(--seed) 9)'></p>
        <p id=y style='color:rgb(var(--self) var(--b) var(--absent))'>";
    let x = style(page, "x");
    assert_eq!(x.color, 0x0c0d0aff);
    assert_eq!(x.background, 0x0e0109ff);
    assert_eq!(style(page, "y").color, 0x050608ff);
}

#[test]
fn declarations_and_repeated_substitutions_have_separate_bounds() {
    for n in [31, 32, 33] {
        let mut css = String::from("--v0:23;");
        for i in 1..n {
            css.push_str(&format!("--v{i}:var(--v{});", i - 1));
        }
        let page = format!("<p id=x style='{css}color:rgb(var(--v{}, 4) 0 0)'>", n - 1);
        assert_eq!(
            style(&page, "x").color,
            if n <= 32 { 0x170000ff } else { 0x040000ff }
        );
    }
    let mut css = String::from("--v0:1;");
    for i in 1..32 {
        css.push_str(&format!("--v{i}:var(--v{0})var(--v{0});", i - 1));
    }
    let page = format!("<p id=x style='{css}color:rgb(var(--v31, 9) 2 3)'>");
    assert_eq!(style(&page, "x").color, 0x090203ff);
}

#[test]
fn names_and_input_components_are_bounded_before_substitution() {
    for size in [127, 128, 129] {
        let name = format!("--{}", "n".repeat(size - 2));
        assert_eq!(
            declarations(&format!("{name}:8")).len(),
            usize::from(size <= 128)
        );
        assert_eq!(
            declarations(&format!("color:var({name})")).len(),
            usize::from(size <= 128)
        );
        let value = "1/**/".repeat(size);
        assert_eq!(
            declarations(&format!("--x:{value}")).len(),
            usize::from(size <= 128)
        );
    }
    for bytes in [1023, 1024, 1025] {
        let prefix = "var(--x,1) 2 3";
        let value = format!("rgb({prefix}/*{}*/)", "x".repeat(bytes - prefix.len() - 4));
        assert_eq!(
            declarations(&format!("color:{value}")).len(),
            usize::from(bytes <= 1024)
        );
        let long = "x".repeat(bytes);
        assert_eq!(
            declarations(&format!("--x:{long}")).len(),
            usize::from(bytes <= 1024)
        );
    }
}

#[test]
fn expanded_component_and_nesting_limits_include_inserted_tokens() {
    for size in [127, 128, 129] {
        // The RGB wrapper and three numbers consume four slots. Consecutive
        // spaces split by comments stay distinct without changing the color.
        let spaces = " /**/".repeat(size - 5);
        let page = format!(
            "<body style='color:blue'><p id=x style='--pair:1{spaces}2;
            color:red;color:rgb(var(--pair) 3)'>"
        );
        assert_eq!(
            style(&page, "x").color,
            if size <= 128 { 0x010203ff } else { 0x0000ffff }
        );
    }
    for depth in [33, 34, 35] {
        let inner = format!("{}1{}", "sign(".repeat(depth - 2), ")".repeat(depth - 2));
        let page = format!(
            "<body style='color:blue'><p id=x style='--value:{inner};
            color:red;color:rgb(calc(var(--value)) 2 3)'>"
        );
        assert_eq!(
            style(&page, "x").color,
            if depth <= 34 { 0x010203ff } else { 0x0000ffff }
        );
        let groups = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
        assert_eq!(
            declarations(&format!("--x:{groups}")).len(),
            usize::from(depth <= 34)
        );
    }
}

#[test]
fn escaped_names_and_empty_fallback_preserve_token_boundaries() {
    let page = r"<body style='--Red:20;--red:10'><p id=x style='--\52 ed:30;
        color:rgb(v\61 r(--Red) var(--r\65 d) 4 var(--missing,));
        --name:important;background:var(--name,blue)'>";
    let x = style(page, "x");
    assert_eq!(x.color, 0x1e0a04ff);
    assert_eq!(x.background, 0);
}
