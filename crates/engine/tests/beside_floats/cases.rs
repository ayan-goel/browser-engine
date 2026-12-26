//! Name, body, then the text, left edge and top of each line. Chrome placed
//! every word of these pages within one pixel of them on 2026-12-26.
use super::Case;

pub const CASES: [Case; 39] = [
    (
        "clipping box fills the room",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden'>a</div><p>b",
        &[("a", 100., 0.), ("b", 100., 36.)],
    ),
    (
        "flow root fills the room",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='display:flow-root'>a</div><p>b",
        &[("a", 100., 0.), ("b", 100., 36.)],
    ),
    (
        "flexible row fills the room",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='display:flex'><b>a</b></div><p>b",
        &[("a", 100., 0.), ("b", 100., 36.)],
    ),
    (
        "both sides",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><i style='float:right;width:80px;height:50px;margin:0px'></i><div style='overflow:hidden;text-align:right'>a</div>",
        &[("a", 512.9, 0.)],
    ),
    (
        "right float only",
        "<i style='float:right;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;text-align:right'>a</div>",
        &[("a", 492.9, 0.)],
    ),
    (
        "float margins count",
        "<i style='float:left;width:100px;height:50px;margin:8px'></i><div style='overflow:hidden'>a</div>",
        &[("a", 116., 0.)],
    ),
    (
        "own margin inside the float",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;margin-left:40px'>a</div>",
        &[("a", 100., 0.)],
    ),
    (
        "own margin past the float",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;margin-left:140px'>a</div>",
        &[("a", 140., 0.)],
    ),
    (
        "exact width fits",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;width:500px'>a</div>",
        &[("a", 100., 0.)],
    ),
    (
        "one pixel too wide",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;width:501px'>a</div>",
        &[("a", 0., 50.)],
    ),
    (
        "padding and border count",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;width:480px;padding:8px;border:2px solid'>a</div>",
        &[("a", 110., 10.)],
    ),
    (
        "padding too wide",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;width:481px;padding:8px;border:2px solid'>a</div>",
        &[("a", 10., 60.)],
    ),
    (
        "minimum width moves it down",
        "<i style='float:left;width:400px;height:30px;margin:0px'></i><div style='overflow:hidden;min-width:300px'>a</div>",
        &[("a", 0., 30.)],
    ),
    (
        "automatic margins share the room",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;width:200px;margin:0 auto'>a</div>",
        &[("a", 250., 0.)],
    ),
    (
        "automatic left margin",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;width:200px;margin-left:auto'>a</div>",
        &[("a", 400., 0.)],
    ),
    (
        "next level of a staircase",
        "<i style='float:left;width:400px;height:20px;margin:0px'></i><i style='float:left;width:300px;height:30px;margin:0px'></i><div style='overflow:hidden;width:250px'>a</div>",
        &[("a", 300., 20.)],
    ),
    (
        "past two levels",
        "<i style='float:left;width:400px;height:20px;margin:0px'></i><i style='float:left;width:300px;height:30px;margin:0px'></i><div style='overflow:hidden;width:350px'>a</div>",
        &[("a", 0., 50.)],
    ),
    (
        "table beside",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><table><tr><td style='width:60px'>a<td>b</table><p>c",
        &[("a", 100., 0.), ("b", 160., 0.), ("c", 100., 36.)],
    ),
    (
        "wide table below",
        "<i style='float:left;width:300px;height:50px;margin:0px'></i><table style='width:350px'><tr><td style='width:200px'>a<td style='width:150px'>b</table>",
        &[("a", 0., 50.), ("b", 200., 50.)],
    ),
    (
        "picture beside",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><img style='display:block;width:300px;height:20px'><p>a",
        &[("a", 100., 36.)],
    ),
    (
        "wide picture below",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><img style='display:block;width:520px;height:20px'><p>a",
        &[("a", 0., 86.)],
    ),
    (
        "text continues around the float",
        "<i style='float:left;width:100px;height:60px;margin:0px'></i><div style='overflow:hidden'>a</div>b",
        &[("a", 100., 0.), ("b", 100., 20.)],
    ),
    (
        "inner floats stay inside",
        "<i style='float:left;width:100px;height:60px;margin:0px'></i><div style='overflow:hidden'><i style='float:left;width:50px;height:40px;margin:0px'></i>a</div><div>b</div>",
        &[("a", 150., 0.), ("b", 100., 40.)],
    ),
    (
        "inner clear ignores the outer float",
        "<i style='float:left;width:100px;height:90px;margin:0px'></i><div style='overflow:hidden'><i style='float:left;width:50px;height:30px;margin:0px'></i><p style='clear:both;margin:0'>a</p></div>b",
        &[("a", 100., 30.), ("b", 100., 50.)],
    ),
    (
        "two boxes in a row",
        "<i style='float:left;width:100px;height:60px;margin:0px'></i><div style='overflow:hidden'>a</div><div style='overflow:hidden'>b</div>",
        &[("a", 100., 0.), ("b", 100., 20.)],
    ),
    (
        "clearing box goes below",
        "<i style='float:left;width:100px;height:60px;margin:0px'></i><div style='overflow:hidden;clear:left'>a</div>",
        &[("a", 0., 60.)],
    ),
    (
        "clearing the other side",
        "<i style='float:left;width:100px;height:60px;margin:0px'></i><div style='overflow:hidden;clear:right'>a</div>",
        &[("a", 100., 0.)],
    ),
    (
        "margin of a box that stays",
        "<p style='margin:0'>a</p><i style='float:left;width:100px;height:50px;margin:0px'></i><div style='overflow:hidden;margin:10px 0'>b</div>",
        &[("a", 0., 0.), ("b", 100., 30.)],
    ),
    (
        "margin of a box that moves",
        "<p style='margin:0'>a</p><i style='float:left;width:300px;height:50px;margin:0px'></i><div style='overflow:hidden;margin:10px 0;width:400px'>b</div>",
        &[("a", 0., 0.), ("b", 0., 70.)],
    ),
    (
        "ordinary box still runs behind",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i><div style='padding-left:20px'>a</div>",
        &[("a", 100., 0.)],
    ),
    (
        "sidebar page",
        "<i style='float:left;width:150px;height:200px;margin:0px'></i><div style='overflow:hidden'><h2 style='margin:10px 0'>a</h2><p>b</p><p>c</p></div><div style='clear:both'>d</div>",
        &[
            ("a", 150., 10.),
            ("b", 150., 46.),
            ("c", 150., 82.),
            ("d", 0., 200.),
        ],
    ),
    (
        "cleared left float",
        "<i style='float:left;width:100px;height:20px;margin:0px'></i><i style='float:left;clear:left;width:60px;height:30px'></i><div style='overflow:hidden'>a</div>",
        &[("a", 100., 0.)],
    ),
    (
        "clear left passes a taller right float",
        "<i style='float:left;width:100px;height:20px;margin:0px'></i><i style='float:right;width:100px;height:70px;margin:0px'></i><p style='clear:left;margin:0'>a</p>",
        &[("a", 0., 20.)],
    ),
    (
        "clear right passes a taller left float",
        "<i style='float:left;width:100px;height:70px;margin:0px'></i><i style='float:right;width:100px;height:20px;margin:0px'></i><p style='clear:right;margin:0'>a</p>",
        &[("a", 100., 20.)],
    ),
    (
        "cleared margin is not added",
        "<i style='float:left;width:100px;height:40px;margin:0px'></i><p style='clear:left;margin:15px 0'>a</p>",
        &[("a", 0., 40.)],
    ),
    (
        "margin past the float needs no clearance",
        "<i style='float:left;width:100px;height:10px;margin:0px'></i><div style='padding-top:1px'></div><p style='clear:left;margin:35px 0'>a</p>",
        &[("a", 0., 36.)],
    ),
    (
        "cleared line break",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i>a<br clear=all>b",
        &[("a", 100., 0.), ("b", 0., 50.)],
    ),
    (
        "line break cleared by a rule",
        "<i style='float:left;width:100px;height:50px;margin:0px'></i>a<br style='clear:left'>b",
        &[("a", 100., 0.), ("b", 0., 50.)],
    ),
    (
        "media object",
        "<div style='overflow:hidden'><i style='float:left;width:60px;height:60px;margin:5px'></i><div style='overflow:hidden'><p>a</p><p>b</p></div></div><p>c",
        &[("a", 70., 16.), ("b", 70., 52.), ("c", 0., 104.)],
    ),
];
