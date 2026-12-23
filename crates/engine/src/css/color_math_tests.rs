use super::{declarations, rejected, style};

fn check(value: &str, expected: u32) {
    assert_eq!(declarations(&format!("color:{value}")).len(), 1, "{value}");
    let page = format!("<p id=x style='color:#123456;color:{value}'>");
    assert_eq!(style(&page, "x").color, expected, "{value}");
}

#[test]
fn arithmetic_preserves_precedence_types_and_half_steps() {
    for (value, expected) in [
        (
            "rgba(calc(1 + 2*3),calc((1 + 2)*3),calc(48/4/2),calc(30%))",
            0x0709064d,
        ),
        (
            "rgb(calc(10 - 3 - 1) calc(1.5*2% / 3) calc(10/4)/calc(1/2))",
            0x06030380,
        ),
        (
            "rgb(calc(300 - 50) calc(-10% + 20%) calc(400/2)/calc(2 - 1.5))",
            0xfa1ac880,
        ),
        (
            "rgba(calc(5%*2),calc(50%),calc(30%/3),calc(.5))",
            0x1a801a80,
        ),
        (
            "rgb(calc(2.4999) calc(2.5) calc(2.5001)/calc(49.999%))",
            0x0203037f,
        ),
        (
            r"r\67 b(c\61 lc(1 /**/+/**/ 2) calc(\70 i*10) S\69 GN(e))",
            0x031f01ff,
        ),
        (
            "rgb(calc(calc(1 + 1)*2) calc(10% + 20%) calc(255*sign(1%)))",
            0x044dffff,
        ),
    ] {
        check(value, expected);
    }
}

#[test]
fn nonfinite_math_propagates_until_the_channel_boundary() {
    for (value, expected) in [
        (
            r"rgb(calc(\69 nfinity) calc(-INFINITY) calc(nAn) / calc(0/0))",
            0xff000000,
        ),
        (
            "rgb(calc(1/0) calc(1/-0) calc(1/(-1*0)) / calc(1/0))",
            0xffff00ff,
        ),
        (
            "rgb(calc(infinity*0 + 42) calc(0/0 + 1) calc(1e308*2))",
            0x0000ffff,
        ),
        (
            "rgb(calc(1%/0),calc(-1%/0),calc(NaN*1%),calc(-infinity))",
            0xff000000,
        ),
        (
            "rgb(calc(1/sign(1/-infinity)) sign(infinity) calc(sign(NaN) + 8))",
            0x000100ff,
        ),
        (
            "rgb(calc(1/calc(-1*0)) calc(2 + calc(-infinity)) 17/0)",
            0x00001100,
        ),
    ] {
        check(value, expected);
    }
}

#[test]
fn signs_follow_the_final_font_and_inherited_color_freezes() {
    let page = "<html style='color:rgb(calc(40 + sign(1rem - 20px)) 0 0);font-size:20px'>
        <style>div {color:rgb(calc(50 + sign(1em - 1rem)*10) 0 0 /
        calc(50% + sign(1em - 20px)*10%)) !important;background:currentcolor;
        border:1px solid rgb(0 calc(4 + sign(1em - 20px)) 0)}
        #a {font-size:19px!important}</style>
        <body id=root><div id=a style='color:blue;font-size:2em'>
        <span id=x style='color:currentcolor;font-size:50px;border-color:currentcolor;
        background:inherit'></span></div>
        <div id=b style='font-size:1rem'></div><div id=c style='font-size:21px'></div></body>";
    assert_eq!(style(page, "root").color, 0x280000ff);
    for (id, red, green, alpha) in [("a", 40, 3, 102), ("b", 50, 4, 128), ("c", 60, 5, 153)] {
        let computed = style(page, id);
        assert_eq!(computed.color, u32::from_be_bytes([red, 0, 0, alpha]));
        assert_eq!(computed.background, computed.color);
        assert_eq!(
            computed.border_color,
            u32::from_be_bytes([0, green, 0, 255])
        );
    }
    let child = style(page, "x");
    assert_eq!(child.color, 0x28000066);
    assert_eq!(child.background, child.color);
    assert_eq!(child.border_color, child.color);
}

#[test]
fn invalid_math_never_displaces_a_valid_declaration() {
    for args in [
        "",
        "1+ 2",
        "1 +2",
        "1/**/+ 2",
        "1 +/**/2",
        "1 +",
        "1 2",
        "1 *",
        "* 2",
        "1//2",
        "1, 2",
        "2 ** 3",
        "(1)2",
        "()",
        "calc()",
        "1% + 1",
        "1 + 0%",
        "1% * 2%",
        "1 / 2%",
        "1em",
        "0px",
        "sign(1em - 1%)",
        "sign(1px + 0)",
        "sign(1cqw)",
        "sign(1,2)",
        "sign()",
        "sign (1)",
        "sign(2px * 2px)",
        "NaN%",
        "infinitypx",
        "1e999",
        "1e999%",
        "var(--r)",
        "url(x)",
        r"\69  nfinity",
    ] {
        rejected(&format!("rgb(calc({args}) 0 0)"));
        rejected(&format!("rgba(1,2,3,calc({args}))"));
    }
    for value in [
        "rgb(infinity 2 3)",
        "rgb(1 2 3/NaN)",
        "rgb((1) 2 3)",
        "rgb(calc(1%),2,3)",
        "rgb(1%,calc(2),3%)",
        "rgb(1 2 calc(3),1)",
        "rgb(calc(1)/**/2 3)",
        "rgb(calc/**/(1) 2 3)",
        "rgb(calc(1) 2 3/calc(1) 2)",
    ] {
        rejected(value);
    }
}

#[test]
fn term_and_depth_limits_include_nested_functions() {
    for count in [31, 32, 33] {
        let terms = format!("sign(1em - 10px) + {}", vec!["1"; count - 2].join(" + "));
        let groups = format!("{}1{}", "(".repeat(count), ")".repeat(count));
        let nested = format!("{}1em{}", "sign(".repeat(count), ")".repeat(count));
        for (args, expected) in [(terms, count - 1), (groups, 1), (nested, 1)] {
            let value = format!("rgb(1 2 calc({args}))");
            if count <= 32 {
                check(&value, 0x010200ff | (expected as u32) << 8);
            } else {
                rejected(&value);
            }
        }
    }
}
