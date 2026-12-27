use super::check;

#[test]
fn ordered_class_replacement_merges_at_the_first_position() {
    let input = "<body><script>const x=document.body,c=x.classList;\
        for(const raw of ['a b c d','a d c b','a  d d c b a']){c.value=raw;\
            if(x.className!==raw||String(c)!==raw||c.length!==4)throw Error();\
            if(!c.replace('b','d')||c.value!=='a d c'||c.item(1)!=='d'||c.item(3)!==null)throw Error()}\
        x.removeAttribute('CLASS');if(c.length||c.value||c.replace('x','y')||x.hasAttribute('class'))throw Error();\
        Object.defineProperty(x,'className',{get(){throw Error()},set(){throw Error()}});\
        x.getAttribute=x.setAttribute=()=>{throw Error()};c.value='a b';\
        if(!c.replace('b','c')||!x.matches('.c')||c.value!=='a c')throw Error()</script>";
    check(input, 0, 1).unwrap();
}

#[test]
fn ordered_class_arguments_run_before_the_live_read() {
    let input = "<body class=old><script>const x=document.body,c=x.classList;let log='';\
        const a={toString(){log+='a';return 'new'}},b={toString(){log+='b';x.className='a new z';return 'b'}};\
        if(!c.replace(a,b)||log!=='ab'||c.value!=='a b z')throw Error();\
        const i={valueOf(){x.className='p q';return 4294967297}};\
        if(c.item(i)!=='q'||c.item(-1)!==null||c.length!==2)throw Error();\
        x.remove();c.value='one\u{a0}two three';if(c.item(0)!=='one\u{a0}two'||c.length!==2)throw Error()</script>";
    check(input, 0, 1).unwrap();
}

#[test]
fn ordered_class_replacement_obeys_style_restrictions() {
    let source = "<style>.before{background:red}.after{background:blue}</style>\
        <body class=before><script>const c=document.body.classList;\
        Promise.resolve().then(()=>{if(!c.replace('before','after'))throw Error()})</script>";
    for mask in 0..4 {
        let expected = if mask & 1 == 0 {
            [0, 0, 255, 255]
        } else {
            [255; 4]
        };
        let pixels = check(source, mask, 1).unwrap();
        assert!(pixels.chunks_exact(4).all(|p| p == expected));
    }
}
