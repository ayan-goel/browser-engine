use super::check;

#[test]
fn readiness_orders_scripts_events_microtasks_and_timers() {
    let input = "<body style='margin:0'><p id=x></p><script>\
        const x=document.getElementById('x');const mark=s=>x.textContent+=s;\
        if(document.readyState!=='loading')throw Error();\
        document.addEventListener('readystatechange',()=>{\
          if(document.readyState==='interactive'){mark('C');queueMicrotask(()=>mark('D'))}\
          else if(document.readyState==='complete')mark('G');else throw Error()});\
        document.addEventListener('DOMContentLoaded',function(e){\
          if(document.readyState!=='interactive'||this!==document||e.target!==document||\
             e.currentTarget!==this||e.isTrusted||e.eventPhase!==2||!e.bubbles||e.cancelable)throw Error();\
          mark('E');Promise.resolve().then(()=>mark('F'))});\
        setTimeout(()=>{if(document.readyState!=='complete')throw Error();mark('H')},0);\
        mark('A')</script><script>mark('B')</script>";
    let expected = "<body style='margin:0'><p>ABCDEFGH</p><script>1</script>";
    assert!(check(input, 0, 1).unwrap() == check(expected, 0, 1).unwrap());
}

#[test]
fn readiness_keeps_listener_identity_and_internal_dispatch_private() {
    let input = "<body id=x><script>\
       const d=document;let seen=0;const gone=()=>{throw Error()};\
       d.addEventListener('DOMContentLoaded',gone);d.removeEventListener('DOMContentLoaded',gone);\
       function once(){if(++seen!==1)throw Error();fire(new Event('DOMContentLoaded'))}\
       d.addEventListener('DOMContentLoaded',once,{once:true});d.addEventListener('DOMContentLoaded',once);\
       const fire=d.dispatchEvent.bind(d);d.dispatchEvent=gone;\
       d.addEventListener('DOMContentLoaded',()=>{if(seen!==1)throw Error();\
         d.getElementById('x').className='done'});\
       d.addEventListener('readystatechange',()=>{if(d.readyState==='complete')\
         fire(new Event('check'))});\
       d.addEventListener('check',()=>{if(d.getElementById('x').className!=='done')throw Error();\
         d.getElementById('x').setAttribute('style','background:red')})</script>";
    let pixels = check(input, 0, 1).unwrap();
    assert!(pixels.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));
}

#[test]
fn readiness_rejects_changed_state_or_lost_checks() {
    let source = "<body id=x><script>\
        if(Reflect.set(document,'readyState','complete'))throw Error();\
        document.addEventListener('DOMContentLoaded',()=>{\
            document.getElementById('x').setAttribute('style','background:blue')})</script>";
    let pixels = check(source, 0, 1).unwrap();
    assert!(pixels.chunks_exact(4).all(|p| p == [0, 0, 255, 255]));
    for bad in [
        "throw Error('private')",
        "Promise.reject(1)",
        "while(true){}",
    ] {
        let input =
            format!("<script>document.addEventListener('DOMContentLoaded',()=>{{{bad}}})</script>");
        assert!(check(&input, 0, 1).is_err());
    }
    assert!(check("<script>1</script>", 0, 1).is_ok());
}
