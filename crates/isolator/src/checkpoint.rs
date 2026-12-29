//! The signed v2 and v4 studies pause one fixed first-tab paint.
use super::{MODULE, Machine, Reject};
use wasmi::{TypedResumableCall, TypedResumableCallOutOfFuel};

const HTML: &[u8] = b"<body style='margin:0;background:#112233;height:240px'>\
                   <a href='guide.html' style='display:block;background:#174e56;width:64px;height:32px'></a>";
// Four additional faces changed the setup cost before each fill. Center
// both samples inside the unfinished rows independently (ADR 071).
const FIRST_PAUSE: u64 = 10_425_000;
const PAGE_PAUSE: u64 = 10_423_000;
const SECOND_SLICE: u64 = 5_000;
const PIXELS: usize = 320 * 240;
const FILL: [u8; 4] = [17, 34, 51, 255];

/// Keep the suspended invocation and its memory alive until the launcher stops us.
pub struct PausedPaint {
    _machine: Machine,
    _call: TypedResumableCallOutOfFuel<u64>,
    pub counts: [u32; 2],
}

// The ordinary guest composites the solid body in row order over white.
// Demand the entire untouched suffix too. A completed frame or a few
// incidental color bytes cannot witness a paint in progress.
fn partial(memory: &[u8]) -> Result<(usize, u32), Reject> {
    let prefix = FILL.repeat(16);
    let start = memory
        .windows(prefix.len())
        .position(|bytes| bytes == prefix)
        .ok_or(Reject::Output)?;
    let pixels = memory
        .get(start..start + PIXELS * 4)
        .ok_or(Reject::Output)?;
    let count = pixels
        .chunks_exact(4)
        .take_while(|pixel| *pixel == FILL)
        .count();
    if count == PIXELS || !pixels[count * 4..].iter().all(|byte| *byte == 255) {
        return Err(Reject::Output);
    }
    Ok((start, count as u32))
}

pub fn pause_paint(bytes: &[u8]) -> Result<PausedPaint, Reject> {
    // Only this study's 320 × 240 job has a known in-progress pixel pattern.
    // The guest still checks the v2 header against independent operation IDs.
    if bytes.len() != 38 + HTML.len()
        || bytes[32..36] != [64, 1, 240, 0]
        || bytes[36..38] != (HTML.len() as u16).to_le_bytes()
        || &bytes[38..] != HTML
    {
        return Err(Reject::Request);
    }
    // Row copies make the fill short. Pause twice within that fill on the pinned build.
    // Any shift to a finished frame or another phase fails the study.
    observe(bytes, FIRST_PAUSE, 2)
}

pub fn pause_page(bytes: &[u8]) -> Result<PausedPaint, Reject> {
    // The v4 prefix adds an offset and policy and widens the HTML length.
    // Require the original surface and markup with no extra resources.
    if bytes.len() != 45 + HTML.len()
        || bytes[32..41] != [64, 1, 240, 0, 0, 0, 0, 0, 0]
        || bytes[41..45] != (HTML.len() as u32).to_le_bytes()
        || &bytes[45..] != HTML
    {
        return Err(Reject::Request);
    }
    // Each entry point has its own fuel value because their request paths differ.
    observe(bytes, PAGE_PAUSE, 8)
}

fn observe(bytes: &[u8], fuel: u64, mode: u32) -> Result<PausedPaint, Reject> {
    let mut machine = Machine::new(MODULE, fuel)?;
    machine.supply(bytes)?;
    let Ok(TypedResumableCall::OutOfFuel(call)) = machine
        .run
        .call_resumable(&mut machine.store, (mode, 1, 32, 32))
    else {
        return Err(Reject::Trap);
    };
    let (start, before) = partial(machine.memory.data(&machine.store))?;
    machine
        .store
        .set_fuel(SECOND_SLICE)
        .map_err(|_| Reject::Trap)?;
    let Ok(TypedResumableCall::OutOfFuel(call)) = call.resume(&mut machine.store) else {
        return Err(Reject::Trap);
    };
    let (end, after) = partial(machine.memory.data(&machine.store))?;
    if start != end || before >= after {
        return Err(Reject::Output);
    }
    Ok(PausedPaint {
        _machine: machine,
        _call: call,
        counts: [before, after],
    })
}

#[cfg(test)]
fn review_window(first: u64) -> impl Iterator<Item = u64> {
    // Bound offline diagnostic cost and check the closest points first.
    (4_000..=80_000)
        .step_by(4_000)
        .flat_map(move |delta| [first - delta, first + delta])
}

#[cfg(test)]
fn report_drift(bytes: &[u8], first: u64, mode: u32, error: Reject) -> ! {
    // Never pass a failed observation. Each protocol needs its own fixture
    // and entry point, as a parser change can move just one of the fills.
    for fuel in review_window(first) {
        if let Ok(sample) = observe(bytes, fuel, mode) {
            panic!(
                "mode {mode} checkpoint {error:?}, review {fuel} fuel at {:?}",
                sample.counts
            );
        }
    }
    panic!("mode {mode} checkpoint {error:?}, no adjacent partial frames in range")
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{Operation, RasterRequest};

    #[test]
    fn review_offsets_are_symmetric_bounded_and_exclude_the_failed_attempt() {
        for first in [FIRST_PAUSE, PAGE_PAUSE] {
            let window: Vec<_> = review_window(first).collect();
            assert_eq!(window.len(), 40);
            for (index, pair) in window.chunks_exact(2).enumerate() {
                let delta = (index as u64 + 1) * 4_000;
                assert_eq!(pair, [first - delta, first + delta]);
            }
        }
    }

    #[test]
    fn blank_finished_short_and_corrupt_surfaces_do_not_prove_progress() {
        let mut pixels = vec![255; PIXELS * 4];
        assert!(partial(&pixels).is_err());
        pixels[..64].copy_from_slice(&FILL.repeat(16));
        assert_eq!(partial(&pixels), Ok((0, 16)));
        assert!(partial(&pixels[..pixels.len() - 1]).is_err());
        pixels[128] = 1;
        assert!(partial(&pixels).is_err());
        assert!(partial(&FILL.repeat(PIXELS)).is_err());
    }

    #[test]
    fn only_the_pending_fixture_reaches_the_paint_checkpoint() {
        let id = Operation::new(1, 32, 32).unwrap();
        let request = RasterRequest {
            width: 320,
            height: 240,
            html: HTML.to_vec(),
            resources: Default::default(),
        };
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let paused =
            pause_paint(&bytes).unwrap_or_else(|error| report_drift(&bytes, FIRST_PAUSE, 2, error));
        let [before, after] = paused.counts;
        assert!(before > 0 && before < after && after < PIXELS as u32);
        eprintln!("Painted pixels {:?}", paused.counts);
        assert!(pause_paint(&bytes[..bytes.len() - 1]).is_err());
        bytes[38] ^= 1;
        assert!(matches!(pause_paint(&bytes), Err(Reject::Request)));
        bytes[38] ^= 1;
        bytes[20] ^= 1;
        assert!(pause_paint(&bytes).is_err());
    }
}

#[cfg(test)]
mod page_tests;
