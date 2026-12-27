use super::check;

#[test]
fn ancestors_follow_the_live_tree_while_dispatch_keeps_its_path() {
    let source = "<body><section id=old data-card=a><div id=inner data-card=b><b id=x></b></div></section>\
        <section id=next data-card=c></section><script>\
        const [old,inner,x,next]=['old','inner','x','next'].map(id=>document.getElementById(id));\
        if(!x.matches('B')||x.closest('#x')!==x||x.closest('[data-card]')!==inner)throw Error();\
        old.addEventListener('click',e=>{\
            if(e.target.closest('section')!==next||e.target.closest('#inner')!==null)throw Error();\
            document.body.setAttribute('style','background:red')});\
        next.addEventListener('click',()=>{throw Error()});\
        x.addEventListener('click',()=>next.append(x));\
        x.dispatchEvent(new Event('click',{bubbles:true}))</script>";
    let pixels = check(source, 0, 1).unwrap();
    assert!(pixels.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));
}

#[test]
fn ancestors_recheck_detached_roots_attributes_and_invalid_selectors() {
    let source = "<script>const root=document.createElement('article');\
        const item=document.createElement('a');root.append(item);\
        if(item.closest('article')!==root||root.closest('body')!==null)throw Error();\
        root.dataset.state='new';if(!root.matches('[data-state=new]'))throw Error();\
        delete root.dataset.state;if(item.closest('[data-state]')!==null)throw Error();\
        for(const f of ['matches','closest']){let rejected=false;\
        try{item[f]('a,div')}catch(e){rejected=e.name==='SyntaxError'}if(!rejected)throw Error()}\
        document.body.append(root);if(item.closest('body')!==document.body)throw Error()</script>";
    check(source, 0, 1).unwrap();
}
