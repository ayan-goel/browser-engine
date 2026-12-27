use super::check;

#[test]
fn roots_match_selectors_and_implied_elements() {
    for prefix in [
        "<!doctype html><p>x</p>",
        "<html><head><title>page</title></head><body>",
    ] {
        let html = format!(
            "{prefix}<script>\
            const d=document,r=d.documentElement,h=d.head,b=d.body;\
            if(!r||!b||!h||r!==d.querySelector('html')||h!==d.querySelector('head')\
            ||b!==d.querySelector('body')||b.parentElement!==r||h.parentElement!==r)throw Error();\
            for(const key of ['documentElement','head','body'])if(Reflect.set(d,key,null))throw Error();\
            d.addEventListener('DOMContentLoaded',()=>{{\
            if(d.body!==b||d.head!==h||d.documentElement!==r)throw Error();b.textContent='ready'}})</script>"
        );
        let expected = check("<body>ready<script>1</script>", 0, 1).unwrap();
        assert!(check(&html, 0, 1).unwrap() == expected);
    }
}

#[test]
fn roots_track_detach_replacement_and_reattachment_without_descendant_fallback() {
    let html = "<body><script>\
        const d=document,r=d.documentElement,h=d.head,b=d.body;\
        b.remove();h.remove();if(d.head!==null||d.body!==null)throw Error();\
        const box=d.createElement('section');r.appendChild(box);box.append(h,b);\
        if(d.head!==null||d.body!==null)throw Error();\
        const next=d.createElement('body');r.append(h,next,b);\
        if(d.body!==next||d.head!==h)throw Error();next.remove();if(d.body!==b)throw Error();\
        r.remove();if(d.documentElement!==null||d.head!==null||d.body!==null)throw Error()</script>";
    check(html, 0, 1).unwrap();
}

#[test]
fn roots_allow_styled_initialization_without_loading_dynamic_scripts() {
    let html = "<body><script>\
        const sheet=document.createElement('style');sheet.textContent='.active{background:red}';\
        document.head.appendChild(sheet);document.body.classList.add('active');\
        const later=document.createElement('script');later.textContent='throw Error()';\
        document.body.appendChild(later);\
        setTimeout(()=>document.body.setAttribute('style','background:blue'),0)</script>";
    for (mask, expected) in [
        (0, [0, 0, 255, 255]),
        (1, [0, 0, 255, 255]),
        (2, [255, 0, 0, 255]),
        (3, [255; 4]),
    ] {
        let pixels = check(html, mask, 1).unwrap();
        assert!(pixels.chunks_exact(4).all(|p| p == expected), "mask {mask}");
    }
}
