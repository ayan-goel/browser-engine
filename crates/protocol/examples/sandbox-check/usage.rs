//! Run one verified maximum case per fresh, unsandboxed test driver.
use protocol::{
    Discovery, DiscoveryTab, FixtureTab, Operation, Phase, RasterRequest, RasterTab, Request,
    Resource,
};
use std::path::Path;

#[allow(unsafe_code)]
fn usage(who: libc::c_int) -> (i64, i64) {
    let mut data = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: Darwin fills the aligned rusage buffer synchronously. Never
    // consume its fields on failure or substitute a missing measurement.
    let data = unsafe {
        assert_eq!(libc::getrusage(who, data.as_mut_ptr()), 0);
        data.assume_init()
    };
    let micros = |t: libc::timeval| t.tv_sec * 1_000_000 + i64::from(t.tv_usec);
    assert!(data.ru_maxrss > 0);
    (
        micros(data.ru_utime) + micros(data.ru_stime),
        data.ru_maxrss,
    )
}

pub(super) fn sample(worker: &Path, root: &Path, case: &str, run: &str) {
    let wire = match case {
        "layout" => layout(worker),
        "raster" => raster(worker, root),
        _ => panic!("unexpected sample"),
    };
    // CPU adds across processes. Darwin reports the largest reaped child
    // RSS in bytes. Keep it separate from the driver's high-water mark.
    let (driver, driver_peak) = usage(libc::RUSAGE_SELF);
    let (workers, worker_peak) = usage(libc::RUSAGE_CHILDREN);
    let total = driver + workers;
    println!("{case},{run},{wire},{driver},{workers},{total},{driver_peak},{worker_peak}");
}

fn operation(n: u64) -> Operation {
    Operation::new(1, n, n).unwrap()
}

fn layout(worker: &Path) -> usize {
    let mut tab = FixtureTab::new(1, worker).unwrap();
    let html = "x ".repeat(8192).into_bytes();
    let bytes = 32 + 2 + html.len();
    tab.start(operation(1), Request { width: 4096, html })
        .unwrap();
    tab.finish(operation(1)).unwrap();
    let runs = &tab.frame().unwrap().runs;
    let count: usize = runs.iter().map(|run| run.text.matches('x').count()).sum();
    assert_eq!(count, 8192);
    // Account framing and each text record without allocating a second reply.
    bytes + 32 + 8 + runs.iter().map(|r| 34 + r.text.len()).sum::<usize>()
}

fn request() -> RasterRequest {
    let mut html = b"<link rel=stylesheet href=s><body><img src=a><img src=b><img src=c>".to_vec();
    html.resize(16384, b' ');
    RasterRequest {
        width: 2048,
        height: 2048,
        html,
        resources: Default::default(),
    }
}

fn styled() -> RasterRequest {
    let mut req = request();
    let mut css = String::from("body{margin:0}img{width:128px;height:128px}");
    css.push_str(&" ".repeat(65536 - css.len()));
    req.resources.insert("s".into(), Resource::Sheet(css));
    req
}

fn scan(worker: &Path, phase: Phase, request: RasterRequest, names: &[&str]) -> usize {
    let mut tab = DiscoveryTab::new(1, worker).unwrap();
    let id = operation(phase as u64);
    let bytes = packet_bytes(&request);
    tab.start(id, Discovery { request, phase }).unwrap();
    tab.finish(id).unwrap();
    assert_eq!(tab.frame().unwrap().names, names);
    bytes + 32 + names.iter().map(|name| 2 + name.len()).sum::<usize>()
}

fn packet_bytes(req: &RasterRequest) -> usize {
    // The two scan requests use the raster payload with different header tags.
    let mut bytes = Vec::new();
    req.write(&mut bytes, operation(1)).unwrap();
    bytes.len()
}

fn maximum(root: &Path) -> RasterRequest {
    let mut req = styled();
    for name in ["a", "b", "c"] {
        let bytes = std::fs::read(root.join(name)).unwrap();
        req.resources.insert(name.into(), Resource::Image(bytes));
    }
    // Unreferenced resources exercise packet copying without extra decodes.
    for i in 0..60 {
        req.resources
            .insert(format!("pad{i}"), Resource::Image(vec![]));
    }
    let remainder = (1 << 20) + 32 - packet_bytes(&req);
    req.resources
        .insert("pad0".into(), Resource::Image(vec![0; remainder]));
    assert_eq!(packet_bytes(&req), (1 << 20) + 32);
    req
}

fn raster(worker: &Path, root: &Path) -> usize {
    let mut bytes = scan(worker, Phase::Sheets, request(), &["s"]);
    bytes += scan(worker, Phase::Images, styled(), &["a", "b", "c"]);
    let mut tab = RasterTab::new(1, worker).unwrap();
    // Retain a full previous frame during replacement to include host copies.
    for n in 3..=4 {
        let req = if n == 3 { request() } else { maximum(root) };
        bytes += packet_bytes(&req);
        tab.start(operation(n), req).unwrap();
        tab.finish(operation(n)).unwrap();
        let frame = tab.frame().unwrap();
        assert_eq!(frame.rgba.len(), 16 << 20);
        assert!(frame.hits.iter().all(|hit| hit.target.is_none()));
        bytes += 32 + 4 + frame.rgba.len() + 10 * frame.hits.len();
        if n == 3 {
            assert!(frame.rgba.iter().all(|&b| b == 255));
        } else {
            for (x, gray) in [(64, 32), (192, 64), (320, 96), (448, 255)] {
                let offset = (64 * 2048 + x) * 4;
                assert_eq!(&frame.rgba[offset..][..4], &[gray, gray, gray, 255]);
            }
        }
    }
    bytes
}
