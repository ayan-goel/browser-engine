use crate::{Error, Frame, Operation, RasterFrame, RasterRequest, Reply, Request};
use std::process::{ChildStdin, ChildStdout};

// Keep the chosen worker mode, validator and reply type together. The sender
// cannot select a decoder by changing the version in its response.
pub(crate) trait Exchange: Send + 'static {
    type Output;
    fn mode(&self) -> Option<&'static str>;
    fn preflight(&self) -> Result<(), Error>;
    fn exchange(
        self,
        input: ChildStdin,
        output: ChildStdout,
        id: Operation,
    ) -> Result<Self::Output, Error>;
}

impl Exchange for Request {
    type Output = Frame;

    fn mode(&self) -> Option<&'static str> {
        None
    }

    fn preflight(&self) -> Result<(), Error> {
        Request::validate(self.width, self.html.len())
    }

    fn exchange(
        self,
        input: ChildStdin,
        output: ChildStdout,
        id: Operation,
    ) -> Result<Frame, Error> {
        self.write(input, id)?;
        match Reply::read(output, id)? {
            Reply::Frame(frame) => Ok(frame),
            Reply::Failed(reason) => Err(Error::Rejected(reason)),
        }
    }
}

impl Exchange for RasterRequest {
    type Output = RasterFrame;

    fn mode(&self) -> Option<&'static str> {
        Some("--raster")
    }

    fn preflight(&self) -> Result<(), Error> {
        self.payload_len().map(|_| ())
    }

    fn exchange(
        self,
        input: ChildStdin,
        output: ChildStdout,
        id: Operation,
    ) -> Result<RasterFrame, Error> {
        self.write(input, id)?;
        RasterFrame::read(output, id, self.width, self.height)
    }
}
