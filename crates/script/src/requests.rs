use crate::offline::Submission;
use crate::page::Page;
use crate::runtime::Failure;

fn open_form() -> Result<Page, Failure> {
    let page = Page::open(include_str!("../fixtures/forms.html"))?;
    page.vm.drain_timers()?;
    page.vm
        .eval(r#"if (byId("term").value !== "old" || byId("edit").value !== "") throw Error();"#)?;
    assert!(page.dom.borrow().offline.submissions.is_empty());
    Ok(page)
}

pub fn reopen() -> Result<(), Failure> {
    open_form().map(drop)
}

pub fn forms(mismatch: bool) -> Result<(), Failure> {
    let page = open_form()?;
    page.vm.eval("submitForms()")?;
    {
        let mut dom = page.dom.borrow_mut();
        let [Submission::Get(get), Submission::Post(post, body)] = &mut dom.offline.submissions[..]
        else {
            return Err(Failure::Script);
        };
        // Corrupt only the observed copy to exercise the comparison failure
        // without issuing another submission or accepting external data.
        if mismatch {
            body.clear();
        }
        // A panic can print the assertion source, including expected bytes.
        // Return only a distinct status so generic script errors fail the test.
        if get.as_str() != "fixture://reader/submit?q=A+%2B%26%2F%C3%A9&tag=first&tag=second"
            || post.as_str() != "fixture://reader/submit"
            || body != "a+b=%E2%98%95%3D%7E*&empty="
        {
            return Err(Failure::Mismatch);
        }
    }
    drop(page);
    reopen()?;
    let next = Page::open("<p>new</p>")?;
    assert!(next.dom.borrow().offline.submissions.is_empty());
    drop(next);
    reopen()
}

pub fn fetch() -> Result<(), Failure> {
    let mut page = Page::open(
        r#"<p id="result">pending</p><script>
        const out = document.getElementById("result");
        fetch("./data#section").then(response => {
            if (!response.ok || response.status !== 200) throw Error();
            response.text().then(value => { out.textContent = value; });
            response.text().catch(() => { out.textContent += " once"; });
        });
        Promise.resolve().then(() => { out.textContent = "waiting"; });
    </script>"#,
    )?;
    assert_eq!(page.paint()?.unwrap().text, ["waiting"]);
    assert_eq!(page.dom.borrow().offline.reads, 0);
    page.vm.drain_timers()?;
    assert_eq!(
        page.paint()?.unwrap().text.join(""),
        "fixture response once"
    );
    assert_eq!(page.dom.borrow().offline.reads, 1);
    Ok(())
}

pub fn denied() -> Result<(), Failure> {
    let page = Page::open(
        r#"<form id="f" action="/submit"><input id="q" name="q"></form>
        <script>
        let rejections = 0;
        const form = document.getElementById("f");
        function refuse() {
            try { form.requestSubmit(); } catch { rejections++; }
        }
        for (const url of ["https://example.org/data", "fixture://other/data",
                           "/missing", "/data?query", "file:///private"]) {
            fetch(url).catch(() => rejections++);
            form.setAttribute("action", url);
            refuse();
        }
        fetch("/data", {method:"POST"}).catch(() => rejections++);
        form.setAttribute("action", "/submit");
        form.setAttribute("method", "delete");
        refuse();
        form.setAttribute("method", "post");
        document.getElementById("q").value = "+".repeat(3000);
        refuse();
        </script>"#,
    )?;
    page.vm.drain_timers()?;
    page.vm.eval("if (rejections !== 13) throw Error()")?;
    let dom = page.dom.borrow();
    assert!(dom.offline.submissions.is_empty());
    assert_eq!(dom.offline.reads, 0);
    Ok(())
}

pub fn bounds() -> Result<(), Failure> {
    let page = Page::open(
        r#"<form id="post" action="/submit" method="post">
        <input id="q" name="q"></form><script>
        const form = document.getElementById("post");
        const q = document.getElementById("q");
        let denied = 0;
        for (const n of [8189, 8190, 8191]) {
            q.setAttribute("value", "a".repeat(n));
            try { form.requestSubmit(); } catch { denied++; }
        }
        if (denied !== 1) throw Error();
        q.value = "a".repeat(8191);
        q.value = "b";
        try { q.value = "c"; } catch { denied++; }
        if (denied !== 2 || q.value !== "b") throw Error();
        for (let i = 2; i < 8; i++) form.requestSubmit();
        try { form.requestSubmit(); } catch { denied++; }
        if (denied !== 3) throw Error();
    </script>"#,
    )?;
    let dom = page.dom.borrow();
    let sizes: Vec<_> = dom
        .offline
        .submissions
        .iter()
        .map(|request| match request {
            Submission::Post(_, body) => body.len(),
            Submission::Get(_) => panic!("unexpected method"),
        })
        .collect();
    assert_eq!(sizes, [8191, 8192, 3, 3, 3, 3, 3, 3]);
    Ok(())
}

pub fn lines() -> Result<(), Failure> {
    let page = Page::open(
        r#"<form id="post" action="/submit" method="post">
        <input id="q" name="q"></form><script>
        const f = document.getElementById("post");
        const q = document.getElementById("q");
        for (const value of ["plain", "\r\n", "\rA\n\r茶\n"]) {
            q.setAttribute("value", value);
            f.requestSubmit();
        }
        q.value = "a\r\nb\nc\r";
        f.requestSubmit();
        if (q.value !== "abc" || q.getAttribute("value") !== "\rA\n\r茶\n") throw Error();
        </script>"#,
    )?;
    let dom = page.dom.borrow();
    let expected = ["q=plain", "q=", "q=A%E8%8C%B6", "q=abc"];
    // Return only a fixed status. Assertion failures must never print form values.
    if dom.offline.submissions.len() != expected.len()
        || dom
            .offline
            .submissions
            .iter()
            .zip(expected)
            .any(|(request, text)| !matches!(request, Submission::Post(_, body) if body == text))
    {
        return Err(Failure::Mismatch);
    }
    Ok(())
}
