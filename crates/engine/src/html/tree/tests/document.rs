//! The parts around the body, templates and the end of the input.
use super::*;

fn compare(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        assert_eq!(whole(source), *expected, "{source}");
    }
}

#[test]
fn heads_and_bodies() {
    compare(&[
        ("", "<html><head></head><body></body></html>"),
        (
            "<!--0--><!doctype html><!--1--> <html lang=a><!--2--><head><!--3--></head><!--4--> 5",
            "<!--0--><!html><!--1--><html lang=a><!--2--><head><!--3--></head><!--4--><body>5</body></html>",
        ),
        (
            "<title>1</title></head><style>2</style><link href=a><body id=b>3",
            "<html><head><title>1</title><style>2</style><link href=a></head><body id=b>3</body></html>",
        ),
        (
            "<head><noscript><link href=a><style>1</style></noscript><title>2</title>3",
            "<html><head><noscript><link href=a><style>1</style></noscript><title>2</title></head>\
             <body>3</body></html>",
        ),
        (
            "<head><noscript><img src=a></noscript>1",
            "<html><head><noscript></noscript></head><body><img src=a>1</body></html>",
        ),
        (
            "<div>1<html lang=a><body id=b><html lang=c id=d><body id=e class=f>2",
            "<html id=d lang=a><head></head><body class=f id=b><div>12</div></body></html>",
        ),
        (
            "<p>1</body> <!--2--></html><!--3-->",
            "<html><head></head><body><p>1 </p></body><!--2--></html><!--3-->",
        ),
        (
            "<p>1</body></html>2<b>3",
            "<html><head></head><body><p>12<b>3</b></p></body></html>",
        ),
        (
            "<frameset><frame src=a><noframes><body id=b>1</noframes>",
            "<html><head><noframes><body id=b>1</noframes></head><body></body></html>",
        ),
        ("</p></div>1", "<html><head></head><body>1</body></html>"),
        ("</br>1", "<html><head></head><body><br>1</body></html>"),
    ]);
}

#[test]
fn templates_take_loose_table_parts() {
    compare(&[
        (
            "<template><tr><td>1<td>2</template>3",
            "<html><head><template><tr><td>1</td><td>2</td></tr></template></head><body>3</body></html>",
        ),
        (
            "<p><template><td>1<b>2</template>3",
            "<html><head></head><body><p><template><td>1<b>2</b></td></template>3</p></body></html>",
        ),
        (
            "<table><template><p>1<tr>2</template><tr><td>3",
            "<html><head></head><body><table><template><p>12</p></template>\
             <tbody><tr><td>3</td></tr></tbody></table></body></html>",
        ),
        (
            "<div><template><col><b>1</div><template>2",
            "<html><head></head><body><div><template><col><template>2</template></template></div></body></html>",
        ),
        ("1</template>2", "<html><head></head><body>12</body></html>"),
    ]);
}

#[test]
fn the_input_may_end_anywhere() {
    let source = "<!doctype html><head><noscript><style>1</style></noscript><title>2</title>\
        <template><tr><td>3</template></head><body><p><b>4<table>5<caption>6<col><tr><td>7\
        <a>8<div>9</a></table><select><option>0<textarea>1</textarea></select></body></html><!--2-->";
    for end in 0..=source.len() {
        let text = whole(&source[..end]);
        assert_eq!(text.matches("<body>").count(), 1, "{end}");
        assert!(text.contains("</body>"), "{end}");
    }
}

#[test]
fn a_leading_newline_belongs_to_the_tag() {
    check(&[
        ("pre", "<pre>\n1</pre>", "<pre>1</pre>"),
        ("listing", "<listing>\n1</listing>", "<listing>1</listing>"),
    ]);
    assert!(whole("<pre><b>\n1").contains("<pre><b>\n1</b></pre>"));
}
