use crate::{
    Error, Frame, Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest,
    References, Reply, Request,
};
use std::process::{ChildStdin, ChildStdout};

// Keep the chosen worker mode, validator and reply type together. The sender
// cannot select a decoder by changing the version in its response.
pub(crate) trait Exchange: Send + 'static {
    type Output;
    fn mode(&self) -> Option<&'static str>;
    fn preflight(&self) -> Result<(), Error>;
    fn repeats(&self) -> bool {
        false
    }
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

impl Exchange for PageRequest {
    type Output = PageFrame;

    fn repeats(&self) -> bool {
        true
    }

    fn mode(&self) -> Option<&'static str> {
        Some("--page")
    }

    fn preflight(&self) -> Result<(), Error> {
        self.payload_len().map(|_| ())
    }

    fn exchange(
        self,
        input: ChildStdin,
        output: ChildStdout,
        id: Operation,
    ) -> Result<PageFrame, Error> {
        self.write(input, id)?;
        PageFrame::read(output, id, self.window)
    }
}

impl Exchange for PageScan {
    type Output = References;

    fn repeats(&self) -> bool {
        true
    }

    fn mode(&self) -> Option<&'static str> {
        Some(match self.phase {
            Phase::Sheets => "--page-sheets",
            Phase::Images => "--page-images",
        })
    }

    fn preflight(&self) -> Result<(), Error> {
        PageScan::preflight(self)
    }

    fn exchange(
        self,
        input: ChildStdin,
        output: ChildStdout,
        id: Operation,
    ) -> Result<References, Error> {
        self.write(input, id)?;
        PageScan::read_names(output, id, self.phase)
    }
}
