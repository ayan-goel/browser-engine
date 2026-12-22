//! Build fixed messages for the signed launcher without linking the engine
//! into the client or placing the expected frame in the renderer bundle.
use protocol::render::{self, Mode};
use protocol::{Assembly, Operation, Phase, RasterFrame, References};
use resources::MediaType;
use std::fs;
use std::path::Path;

const HTML: &[u8] = include_bytes!("../../../tests/fixtures/color.html");
const CSS: &[u8] = include_bytes!("../../../tests/fixtures/color.css");
const IMAGES: [(&str, MediaType, &[u8]); 3] = [
    (
        "pattern.png",
        MediaType::Png,
        include_bytes!("../../../tests/fixtures/pattern.png"),
    ),
    (
        "pattern.jpg",
        MediaType::Jpeg,
        include_bytes!("../../../tests/fixtures/pattern.jpg"),
    ),
    (
        "pattern.gif",
        MediaType::Gif,
        include_bytes!("../../../tests/fixtures/pattern.gif"),
    ),
];

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [service, client] = args.as_slice() else {
        panic!("Expected service and client resource directories")
    };
    let mut page = Assembly::new(2, 1, 1024, 1800, HTML.to_vec()).unwrap();
    let emit = |id: Operation, mode: Mode, request: Vec<u8>| {
        let mut reply = Vec::new();
        render::serve(mode, id, request.as_slice(), &mut reply).unwrap();
        let [2, 1, sequence] = id.ids() else {
            panic!("Wrong document")
        };
        let name = format!("page-{sequence}");
        // The trusted build supplies reply lengths independently of the
        // child so a wire header can never choose the launcher's allocation.
        fs::write(Path::new(service).join(format!("{name}.request")), request).unwrap();
        fs::write(
            Path::new(service).join(format!("{name}.size")),
            reply.len().to_string(),
        )
        .unwrap();
        fs::write(Path::new(client).join(format!("{name}.reply")), &reply).unwrap();
        reply
    };
    for (phase, mode) in [(Phase::Sheets, Mode::Sheets), (Phase::Images, Mode::Images)] {
        let (id, scan) = page.begin(phase).unwrap();
        let mut bytes = Vec::new();
        scan.write(&mut bytes, id).unwrap();
        let output = emit(id, mode, bytes);
        let refs = References::read(output.as_slice(), id, phase).unwrap();
        match phase {
            Phase::Sheets => assert_eq!(refs.names, ["./color.css"]),
            Phase::Images => assert_eq!(
                refs.names,
                ["pattern.png", "pattern.jpg", "pattern.gif", "absent.png"]
            ),
        }
        page.accept(id, refs).unwrap();
        match phase {
            Phase::Sheets => page
                .attach("./color.css", MediaType::Css, CSS.to_vec())
                .unwrap(),
            Phase::Images => {
                for (name, media, bytes) in IMAGES {
                    page.attach(name, media, bytes.to_vec()).unwrap();
                }
                page.omit("absent.png").unwrap();
            }
        }
    }
    let id = Operation::new(2, 1, 3).unwrap();
    let mut bytes = Vec::new();
    page.finish().unwrap().write(&mut bytes, id).unwrap();
    let output = emit(id, Mode::Raster, bytes);
    let frame = RasterFrame::read(output.as_slice(), id, 1024, 1800).unwrap();
    assert!(
        frame
            .hits
            .iter()
            .any(|h| h.target.as_deref() == Some("index.html#navigation"))
    );
}
