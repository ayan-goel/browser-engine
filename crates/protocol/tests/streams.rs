use protocol::{
    Error, Operation, Reply, Request,
    render::{self, Mode},
};

#[test]
fn selected_decoder_handles_one_request_without_inheriting_io() {
    let id = Operation::new(1, 2, 3).unwrap();
    let mut request = vec![];
    Request {
        width: 320,
        html: b"<p>Hello</p>".to_vec(),
    }
    .write(&mut request, id)
    .unwrap();
    let mut output = vec![];
    for mode in [Mode::Raster, Mode::Sheets, Mode::Images] {
        assert_eq!(
            render::serve(mode, id, request.as_slice(), &mut output),
            Err(Error::Malformed)
        );
        assert!(output.is_empty());
    }
    render::serve(Mode::Layout, id, request.as_slice(), &mut output).unwrap();
    let Reply::Frame(frame) = Reply::read(output.as_slice(), id).unwrap() else {
        panic!("missing frame")
    };
    assert_eq!(frame.runs[0].text, "Hello");
    assert_eq!(frame.runs[0].width, 50.);
}
