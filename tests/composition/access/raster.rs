//! Test entry point for v4 only. The guest and its limits stay unchanged.
#![deny(unsafe_code)]

#[path = "../../launch-study/access.rs"]
mod access;

#[cfg(target_os = "macos")]
#[path = "../../../crates/protocol/src/bin/fixture-worker/limits.rs"]
mod limits;

#[cfg(target_os = "macos")]
#[path = "../../../crates/isolator/src/resident.rs"]
mod resident;

fn request<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<([u64; 3], u32)> {
    let mut number = || args.next()?.parse::<u64>().ok().filter(|id| *id != 0);
    let ids = [number()?, number()?, number()?];
    let mode = match args.next()? {
        "--page-sheets" => 6,
        "--page-images" => 7,
        "--page" => 8,
        _ => return None,
    };
    args.next().is_none().then_some((ids, mode))
}

#[cfg(target_os = "macos")]
fn main() -> std::io::Result<()> {
    use std::io::{self, Read, Write};
    use std::time::{Duration, Instant};

    // INVARIANT: Limits precede even the test opens. No input reaches the
    // interpreter if a control is missing or a denial is inconclusive.
    let deadline = Instant::now() + Duration::from_secs(5);
    if !limits::install(3)
        || !resident::start(deadline)
        || !access::check(Some(io::ErrorKind::PermissionDenied))
    {
        return Err(io::Error::other("Access check failed"));
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (ids, mode) =
        request(args.iter().map(String::as_str)).ok_or(io::ErrorKind::InvalidInput)?;
    let mut packet = Vec::new();
    io::stdin()
        .lock()
        .take((isolator::MAX_REQUEST + 1) as u64)
        .read_to_end(&mut packet)?;
    let reply = isolator::serve(mode, ids, &packet).map_err(|_| io::ErrorKind::InvalidData)?;
    resident::check_peak();
    io::stdout().lock().write_all(&reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_v4_with_three_nonzero_ids() {
        for (arg, mode) in [("--page-sheets", 6), ("--page-images", 7), ("--page", 8)] {
            assert_eq!(
                request(["1", "2", "3", arg].into_iter()),
                Some(([1, 2, 3], mode))
            );
        }
        assert!(request(["1", "2", "3"].into_iter()).is_none());
        assert!(request(["1", "2", "3", "--raster"].into_iter()).is_none());
        assert!(request(["1", "0", "3", "--page"].into_iter()).is_none());
        assert!(request(["1", "2", "3", "--page", "4"].into_iter()).is_none());
    }

    #[test]
    fn no_ambient_authority() {
        assert!(option_env!("STUDY_ROOT").is_none());
        assert!(!access::check(None));
        assert!(!access::check(Some(std::io::ErrorKind::PermissionDenied)));
    }
}
