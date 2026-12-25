use super::super::{marker, segment};
use super::{Frame, Limit, Malformed, Pass, Plane, Result, Scan, Tables, Unsupported};

// Fixed slots keep even malformed scan scripts allocation-free. Bound
// repeated work independently because an EOB run can cover many blocks.
pub(super) struct Plan<'a> {
    pub scans: [Option<Scan<'a>>; 16],
    pub visits: usize,
}

pub(super) fn parse<'a>(
    frame: &Frame<'_>,
    mut tables: Tables<'a>,
    mut data: &'a [u8],
) -> Result<Plan<'a>> {
    let mut plan = Plan {
        scans: [const { None }; 16],
        visits: 0,
    };
    let mut levels = [[None; 64]; 3];
    let mut slots = plan.scans.iter_mut();
    loop {
        let slot = slots.next().ok_or(Limit("JPEG scans"))?;
        let header = segment(&mut data)?;
        let (scan, visits) = scan_header(frame, &tables, &mut levels, header, &mut data)?;
        *slot = Some(scan);
        plan.visits += visits;
        if plan.visits > 1_048_576 {
            return Err(Limit("JPEG scan work"));
        }
        loop {
            match marker(&mut data)? {
                0xc4 => tables.codes(segment(&mut data)?)?,
                0xda => break,
                0xd9 => {
                    if !data.is_empty()
                        || levels[..frame.count]
                            .iter()
                            .flatten()
                            .any(|&v| v != Some(0))
                    {
                        return Err(Malformed);
                    }
                    return Ok(plan);
                }
                0xd0..=0xd7 => return Err(Unsupported),
                _ => return Err(Malformed),
            }
        }
    }
}

fn scan_header<'a>(
    frame: &Frame<'_>,
    tables: &Tables<'a>,
    levels: &mut [[Option<u8>; 64]; 3],
    header: &[u8],
    data: &mut &'a [u8],
) -> Result<(Scan<'a>, usize)> {
    let [count, ref selectors @ .., start, end, approx] = *header else {
        return Err(Malformed);
    };
    let high = approx >> 4;
    let low = approx & 15;
    if selectors.len() != 2 * count as usize || start > end || end > 63 {
        return Err(Malformed);
    }
    // An eight-bit frame needs at most ten magnitude bits. With
    // this bound a DC correction can only set bits zero through nine.
    if low > 10 || high > 10 || (high != 0 && high != low + 1) {
        return Err(Malformed);
    }
    let previous = (high != 0).then_some(high);
    let (pass, visits) = if start == 0 {
        if end != 0 || count as usize != frame.count {
            return Err(Unsupported);
        }
        let mut dc = [None; 3];
        for (i, pair) in selectors.as_chunks::<2>().0.iter().enumerate() {
            if pair[0] != frame.first_id + i as u8 || pair[1] & 15 != 0 || levels[i][0] != previous
            {
                return Err(Malformed);
            }
            if high == 0 {
                dc[i] = Some(tables.dc(pair[1] >> 4)?);
            } else if pair[1] != 0 {
                return Err(Malformed);
            }
            levels[i][0] = Some(low);
        }
        (Pass::Dc(dc), frame.blocks())
    } else {
        let [id, code] = *selectors else {
            return Err(Unsupported);
        };
        let channel = id.checked_sub(frame.first_id).ok_or(Malformed)? as usize;
        if channel >= frame.count || levels[channel][0].is_none() || code >> 4 != 0 {
            return Err(Malformed);
        }
        // A merged refinement band is valid only if every position
        // reached the same preceding bit, including positions still zero.
        let band = start as usize..=end as usize;
        let positions = &mut levels[channel][band.clone()];
        if positions.iter().any(|&level| level != previous) {
            return Err(Malformed);
        }
        positions.fill(Some(low));
        let plane = Plane::new(frame, channel);
        let visits = plane.columns * plane.rows;
        (
            Pass::Ac {
                plane,
                band,
                table: tables.ac(code)?,
            },
            visits,
        )
    };
    // FF 00 is a stuffed byte. Keep each entropy slice and its active
    // tables together so later DHT replacements cannot affect it.
    let len = data
        .windows(2)
        .position(|p| p[0] == 255 && p[1] != 0)
        .ok_or(Malformed)?;
    let payload = data.split_off(..len).ok_or(Malformed)?;
    Ok((
        Scan {
            data: payload,
            pass,
            low,
            refine: high != 0,
        },
        visits,
    ))
}
