// IMF-fixdate only. Validate the calendar without reading or adjusting a clock.
// A malformed timestamp must never acquire a local timezone or an inferred year.
pub(super) fn valid(value: &str) -> bool {
    let mut fields = value.split(' ');
    let [
        Some(weekday),
        Some(day),
        Some(month),
        Some(year),
        Some(time),
        Some("GMT"),
        None,
    ] = std::array::from_fn(|_| fields.next())
    else {
        return false;
    };
    let (Some(day), Some(year)) = (decimal(day, 2), decimal(year, 4)) else {
        return false;
    };
    let mut clock = time.split(':');
    for limit in [24, 60, 60] {
        let Some(n) = clock.next().and_then(|part| decimal(part, 2)) else {
            return false;
        };
        if n >= limit {
            return false;
        }
    }
    clock.next().is_none() && calendar(weekday, day, month, year)
}

fn decimal(value: &str, width: usize) -> Option<usize> {
    if value.len() != width || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn calendar(weekday: &str, day: usize, month: &str, year: usize) -> bool {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const WEEK: [&str; 7] = ["Mon,", "Tue,", "Wed,", "Thu,", "Fri,", "Sat,", "Sun,"];
    let Some(index) = MONTHS.iter().position(|&name| name == month) else {
        return false;
    };
    let mut lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) {
        lengths[1] = 29;
    }
    if year == 0 || day == 0 || day > lengths[index] {
        return false;
    }
    // 0001-01-01 was Monday in the proleptic Gregorian calendar. Four
    // decimal year digits bound the elapsed day count below four million.
    let y = year - 1;
    let elapsed = 365 * y + y / 4 - y / 100 + y / 400;
    let ordinal = lengths[..index].iter().sum::<usize>() + day;
    WEEK[(elapsed + ordinal - 1) % 7] == weekday
}
