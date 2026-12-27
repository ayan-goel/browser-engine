use super::check;

#[test]
fn presence_changes_hidden_paint_and_preserves_style_policy() {
    let input = "<style>[data-on]{background:blue}</style><body style='margin:0'>\
        <div id=x hidden style='background:red'>A</div><div id=y>B</div><script>\
        const x=document.getElementById('x'),y=document.getElementById('y');\
        document.addEventListener('DOMContentLoaded',()=>{x.removeAttribute('HIDDEN');\
        if(!x.toggleAttribute('data-on')||!y.toggleAttribute('hidden',true))throw Error();\
        x.removeAttribute('style')})</script>";
    let expected = "<style>[data-on]{background:blue}</style><body style='margin:0'>\
        <div data-on>A</div><script>1</script>";
    for mask in 0..4 {
        let actual = check(input, mask, 1).unwrap();
        assert!(actual == check(expected, mask, 1).unwrap());
        assert_eq!(
            actual.chunks_exact(4).any(|p| p == [0, 0, 255, 255]),
            mask & 1 == 0
        );
    }
}

#[test]
fn presence_uses_live_values_and_converts_names_only_once() {
    let source = "<body><div id=x data-a=value></div><script>\
        const x=document.getElementById('x');let count=0;\
        const key={toString(){count++;x.removeAttribute('data-a');return 'DATA-A'}};\
        if(!x.toggleAttribute(key)||count!==1||x.dataset.a!=='')throw Error();\
        if(x.toggleAttribute('data-a',undefined)||'a' in x.dataset)throw Error();\
        if(!x.toggleAttribute('data-a',undefined)||x.toggleAttribute('data-a',false))throw Error();\
        x.remove();x.toggleAttribute('hidden');x.removeAttribute('id');\
        if(!x.matches('[hidden]')||x.matches('#x'))throw Error();\
        document.body.appendChild(x);if(document.getElementById('x')!==null)throw Error()</script>";
    check(source, 0, 1).unwrap();
}

#[test]
fn presence_releases_a_slot_and_retains_other_values_at_capacity() {
    let input = "<body><script>const x=document.createElement('p');\
        for(let i=0;i<256;i++)x.setAttribute('a'+i,'v');\
        let refused=false;try{x.toggleAttribute('extra')}catch(e){refused=e.name==='TypeError'}\
        if(!refused||x.hasAttribute('extra')||!x.toggleAttribute('a0',1)||x.getAttribute('a0')!=='v')throw Error();\
        x.removeAttribute('A0');if(!x.toggleAttribute('extra')||x.getAttribute('extra')!=='')throw Error()</script>";
    check(input, 0, 1).unwrap();
}
