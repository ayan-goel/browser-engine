use super::check;

#[test]
fn reflected_ids_follow_tree_order_and_do_not_resolve_empty_values() {
    let source = "<body><div></div><p id=keep></p><script>\
        const d=document,x=d.querySelector('div'),p=d.getElementById('keep');\
        if(x.id!==''||p.id!=='keep')throw Error();\
        let calls=0;x.id={toString(){calls++;return 'keep'}};\
        if(calls!==1||d.getElementById('keep')!==x||!x.matches('#keep'))throw Error();\
        x.remove();if(x.id!=='keep'||d.getElementById('keep')!==p)throw Error();\
        d.body.append(x);if(d.getElementById('keep')!==p)throw Error();\
        x.id='';if(x.getAttribute('id')!==''||d.getElementById('')!==null)throw Error();\
        p.removeAttribute('id');if(p.id!==''||d.getElementById('keep')!==null)throw Error()</script>";
    check(source, 0, 1).unwrap();
}

#[test]
fn reflected_hidden_handles_keywords_and_multiple_changes() {
    let source = "<body><p hidden=UNTIL-FOUND>A</p><script>\
        const x=document.querySelector('p');if(x.hidden!=='until-found')throw Error();\
        x.setAttribute('hidden','false');if(x.hidden!==true)throw Error();\
        x.hidden='Until-Found';if(x.getAttribute('hidden')!=='until-found')throw Error();\
        for(const v of [true,1,'false','visible']){x.hidden=v;\
          if(x.getAttribute('hidden')!==''||x.hidden!==true)throw Error()}\
        for(const v of [false,0,NaN,'']){x.hidden=true;x.hidden=v;\
          if(x.hasAttribute('hidden')||x.hidden!==false)throw Error()}\
        x.toggleAttribute('hidden');if(!x.hidden)throw Error()</script>";
    assert!(check(source, 0, 1).unwrap().iter().all(|b| *b == 255));
}

#[test]
fn reflected_edits_repaint_once_under_the_original_style_rules() {
    let start = "<style>#shown{background:red}</style><body><p hidden style='background:blue'>A</p><b>B</b>";
    let source = format!(
        "{start}<script>document.addEventListener('DOMContentLoaded',()=>{{\
        const x=document.querySelector('p');x.id='shown';x.hidden=false;\
        document.querySelector('b').hidden=true}})</script>"
    );
    let expected = "<style>#shown{background:red}</style><body><p id=shown style='background:blue'>A</p><script>1</script>";
    for mask in 0..4 {
        assert!(check(&source, mask, 1).unwrap() == check(expected, mask, 1).unwrap());
    }
}
