use super::check;

#[test]
fn delegation_preserves_order_phases_and_cancellation() {
    let source = "<body style='margin:0'><section id=card><b id=x></b></section><p id=log></p>\
        <script>const d=document,x=d.querySelector('#x'),card=x.closest('section'),log=d.querySelector('#log');\
        function watch(node,mark,capture,phase){node.addEventListener('click',function(e){\
            if(this!==node||e.target!==x||e.currentTarget!==node||e.eventPhase!==phase||e.isTrusted)throw Error();\
            log.textContent+=mark;if(mark==='F')e.preventDefault()},capture)}\
        watch(d,'A',true,1);watch(card,'B',true,1);watch(x,'C',true,2);\
        watch(x,'D',false,2);watch(card,'E',false,3);watch(d,'F',false,3);\
        const e=new Event('click',{bubbles:true,cancelable:true});\
        if(x.dispatchEvent(e)||e.currentTarget!==null||e.eventPhase!==0)throw Error()</script>";
    let expected =
        "<body style='margin:0'><section><b></b></section><p>ABCDEF</p><script>1</script>";
    assert!(check(source, 0, 1).unwrap() == check(expected, 0, 1).unwrap());
}

#[test]
fn delegation_freezes_membership_but_nested_events_recheck_it() {
    let source = "<body><div id=x></div><script>\
        const d=document,x=d.getElementById('x');let count=0;\
        d.addEventListener('outer',()=>{count++;x.remove();x.dispatchEvent(new Event('inner',{bubbles:true}))},true);\
        d.addEventListener('inner',()=>{throw Error('detached')});\
        d.addEventListener('outer',()=>{if(++count!==2||x.parentElement!==null)throw Error();\
          d.body.setAttribute('style','background:red')});\
        x.dispatchEvent(new Event('outer',{bubbles:true}));\
        x.addEventListener('second',()=>d.body.appendChild(x));\
        d.addEventListener('second',()=>{throw Error('late attach')});\
        x.dispatchEvent(new Event('second',{bubbles:true}));if(x.parentElement!==d.body)throw Error()</script>";
    let pixels = check(source, 0, 1).unwrap();
    assert!(pixels.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));
}

#[test]
fn delegation_uses_real_parents_and_honors_stops_and_nonbubbling_events() {
    let source = "<body><div id=x></div><script>const d=document,x=d.getElementById('x');let count=0;\
        Object.defineProperty(x,'parentElement',{get(){throw Error('page getter')}});\
        d.addEventListener('note',()=>count++,true);\
        d.addEventListener('note',()=>{throw Error('nonbubble')});\
        x.dispatchEvent(new Event('note'));\
        d.addEventListener('stop',e=>{count++;e.stopPropagation()},true);\
        x.addEventListener('stop',()=>{throw Error('target')});\
        x.dispatchEvent(new Event('stop',{bubbles:true}));\
        if(count!==2)throw Error()</script>";
    check(source, 0, 1).unwrap();
}
