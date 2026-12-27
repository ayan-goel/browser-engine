//! Compiled synthetic inputs only. No process input reaches these tests.
use super::*;
use std::io::Cursor;

fn check(html: &str, mask: u8, scale: u8) -> Result<Vec<u8>, Failure> {
    let binding = Binding::new(View::new(3, 7, 120, 80, scale).unwrap(), mask, html.len()).unwrap();
    let bytes = [binding.opening().as_slice(), html.as_bytes()].concat();
    let mut reply = Vec::new();
    if let Err(reason) = render(binding, Cursor::new(bytes), &mut reply) {
        assert!(reply.is_empty());
        return Err(reason);
    }
    assert_eq!(&reply[..wire::HEADER], &binding.frame_header());
    assert_eq!(reply.len(), wire::HEADER + 120 * 80 * 4);
    Ok(reply.split_off(wire::HEADER))
}

#[test]
fn scripts_and_reactions_commit_one_final_frame() {
    let dynamic = "<body style='margin:0'><p id=x>old</p><script>\
        const x = document.getElementById('x'); x.textContent='A';\
        Promise.resolve().then(()=>x.textContent+='B');</script>\
        <script>x.textContent+='C'; setTimeout(()=>x.textContent='late',1)</script>";
    for scale in [1, 2, 3] {
        let actual = check(dynamic, 0, scale).unwrap();
        let expected = check(
            "<body style='margin:0'><p>ABC</p><script>1</script>",
            0,
            scale,
        )
        .unwrap();
        assert!(actual == expected);
        assert!(actual.iter().any(|b| *b != 255));
    }
}

#[test]
fn style_policy_survives_dom_edits() {
    let source = "<style>.on {background:red}</style><body id=x><script>\
        const x=document.getElementById('x');x.className='on';\
        x.setAttribute('style','background:blue')</script>";
    for (mask, color) in [
        (0, [0, 0, 255, 255]),
        (1, [0, 0, 255, 255]),
        (2, [255, 0, 0, 255]),
        (3, [255; 4]),
    ] {
        let pixels = check(source, mask, 1).unwrap();
        assert!(pixels.chunks_exact(4).all(|p| p == color), "mask {mask}");
    }
}

#[test]
fn fresh_documents_have_no_host_facilities_or_predecessor_state() {
    check("<script>globalThis.old='test'</script>", 0, 1).unwrap();
    check(
        "<script>for (const key of ['old','fetch','eval','Function','Proxy','SharedArrayBuffer',\
        'Atomics','process','require','XMLHttpRequest','WebSocket','localStorage','navigator']) {\
        if (key in globalThis) throw Error('unexpected global'); }\
        if ('requestSubmit' in document.createElement('form')) throw Error('submit');</script>",
        0,
        1,
    )
    .unwrap();
}

#[test]
fn no_frame_survives_a_failed_turn_or_document() {
    for source in [
        "<script>throw Error('private')</script>",
        "<script>Promise.reject(1)</script>",
        "<script>1</script><script>const = 2</script>",
        "<script>1</script><base href='/'>",
        "<script>for(let i=0;i<1001;i++)setTimeout(()=>{},0)</script>",
    ] {
        assert!(check(source, 0, 1).is_err());
    }
    assert!(matches!(
        check("<script>while(true){}</script>", 0, 1),
        Err(Failure::Deadline)
    ));
    check("<script>1</script>", 0, 1).unwrap();
}

#[test]
fn launch_arguments_are_canonical_and_complete() {
    for (args, ok) in [
        ("7 1 320 200 1 0 18", true),
        ("7 1 320 200 1 0 18 9", false),
        ("7 1 0 200 1 0 18", false),
        ("+7 1 320 200 1 0 18", false),
        ("7 1 320 200 1 4 18", false),
        ("7 1 320 200 1 0 65537", false),
        ("7 1 320 200 1 0 01", false),
        ("7 1 320 200 1 0", false),
    ] {
        assert_eq!(arguments(args.split(' ').map(String::from)).is_some(), ok);
    }
}

#[test]
fn startup_callbacks_follow_scripts_and_drain_microtasks_before_the_next_callback() {
    let source = "<body style='margin:0'><p id=x></p><script>\
        const x=document.getElementById('x');x.textContent='A';\
        const append=s=>x.textContent+=s;\
        setTimeout(s=>{append(s);queueMicrotask(()=>append('E'));setTimeout(append,0,'G')},0,'D');\
        const gone=setTimeout(append,0,'bad');clearInterval(gone);\
        const tick=setInterval(()=>{clearTimeout(tick);append('F')},-1);\
        setTimeout(append,1,'late');Promise.resolve().then(()=>append('B'))</script>\
        <script>append('C')</script>";
    let actual = check(source, 0, 1).unwrap();
    let expected = check(
        "<body style='margin:0'><p>ABCDEFG</p><script>1</script>",
        0,
        1,
    )
    .unwrap();
    assert!(actual == expected);
}

#[test]
fn failed_startup_work_never_publishes_a_partial_edit() {
    for task in [
        "throw Error('private')",
        "Promise.reject(1)",
        "while(true){}",
    ] {
        let source = format!(
            "<body id=x><script>setTimeout(()=>{{document.getElementById('x').textContent='lost';{task}}},0)</script>"
        );
        assert!(check(&source, 0, 1).is_err());
    }
    check("<script>setTimeout(()=>{},1)</script>", 0, 1).unwrap();
}

#[test]
fn startup_interval_counts_every_firing_without_advancing_time() {
    for turns in [999, 1000, 1001] {
        let source = format!(
            "<body id=x><script>let n=0;const id=setInterval(()=>{{\
            if(++n==={turns}){{clearInterval(id);document.getElementById('x').setAttribute('style','background:red')}}\
            }},0)</script>"
        );
        match check(&source, 0, 1) {
            Ok(pixels) => {
                assert!(turns <= 1000);
                assert!(pixels.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));
            }
            Err(reason) => assert!(turns == 1001 && matches!(reason, Failure::Timers)),
        }
    }
}

#[path = "readiness.rs"]
mod readiness;

#[path = "roots.rs"]
mod roots;

#[path = "ancestors.rs"]
mod ancestors;

#[path = "delegation.rs"]
mod delegation;

#[path = "presence.rs"]
mod presence;

#[path = "reflected.rs"]
mod reflected;

#[path = "membership.rs"]
mod membership;

#[path = "class_tokens.rs"]
mod class_tokens;
