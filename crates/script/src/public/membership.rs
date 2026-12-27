use super::check;

#[test]
fn membership_distinguishes_owner_and_live_parent_after_replacement() {
    let source = "<body><section><div><p>A</p></div></section><script>\
        const d=document,outer=d.querySelector('section'),box=d.querySelector('div'),p=d.querySelector('p');\
        if(!outer.contains(p)||!p.isConnected||p.ownerDocument!==d)throw Error();\
        outer.textContent='B';if(box.isConnected||p.isConnected||!box.contains(p))throw Error();\
        if(d.contains(p)||outer.contains(p)||p.ownerDocument!==d)throw Error();\
        d.body.append(p);if(!d.contains(p)||!p.isConnected||box.contains(p))throw Error()</script>";
    let expected = "<body><section>B</section><p>A</p><script>1</script>";
    assert!(check(source, 0, 1).unwrap() == check(expected, 0, 1).unwrap());
}

#[test]
fn membership_is_live_while_event_delivery_uses_the_original_path() {
    let source = "<body><section><b id=x></b></section><script>\
        const d=document,x=d.getElementById('x'),section=x.parentElement;\
        Object.defineProperty(x,'parentElement',{get(){throw Error()}});\
        d.addEventListener('step',()=>section.remove(),true);\
        x.addEventListener('step',()=>{if(x.isConnected||!section.contains(x))throw Error()});\
        d.addEventListener('step',e=>{if(d.contains(e.target)||x.ownerDocument!==d)throw Error();\
            d.body.setAttribute('style','background:blue')});\
        x.dispatchEvent(new Event('step',{bubbles:true}))</script>";
    let pixels = check(source, 0, 1).unwrap();
    assert!(pixels.chunks_exact(4).all(|p| p == [0, 0, 255, 255]));
}

#[test]
fn membership_rejects_forged_nodes_and_tracks_the_original_document() {
    let source = "<body><script>const d=document,x=d.createElement('div');\
        if(x.isConnected||x.ownerDocument!==d||!x.contains(x)||d.contains(x))throw Error();\
        if(Reflect.set(x,'ownerDocument',null)||Reflect.set(d,'isConnected',false))throw Error();\
        for(const fake of [{},Object.create(x),Object.create(d),42]){let denied=false;\
            try{d.contains(fake)}catch(e){denied=e.name==='TypeError'}if(!denied)throw Error()}\
        globalThis.document={};d.body.append(x);if(x.ownerDocument!==d||!x.isConnected)throw Error()</script>";
    check(source, 0, 1).unwrap();
}
