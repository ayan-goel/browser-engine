//! Certificate dates as Unix seconds. webpki enforces them but keeps them
//! private, and the policy tier depends on the exact interval.

use super::Der;

const UTC: u8 = 0x17;
const GENERALIZED: u8 = 0x18;
const DAY: u64 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Lifetime {
    pub not_before: u64,
    pub not_after: u64,
}

impl Lifetime {
    pub(super) fn read(body: &[u8]) -> Option<Self> {
        let mut fields = Der(body);
        let lifetime = Self {
            not_before: time(&mut fields)?,
            not_after: time(&mut fields)?,
        };
        fields.finished().then_some(lifetime)
    }

    /// Whole days, counting both endpoints and rounding a partial day up.
    pub(in super::super) fn days(self) -> Option<u64> {
        // Apple counts the final second. One second above 180 days moves the
        // certificate into the three-log tier (ADR 113).
        let seconds = self
            .not_after
            .checked_sub(self.not_before)?
            .checked_add(1)?;
        Some(seconds.div_ceil(DAY))
    }
}

/// Reads one UTCTime or GeneralizedTime. RFC 5280 requires seconds and Z.
pub(in super::super::super) fn time(fields: &mut Der<'_>) -> Option<u64> {
    let (year, rest) = if let Some(text) = fields.optional(UTC) {
        let (digits, rest) = text.split_at_checked(2)?;
        let short = number(digits)?;
        // RFC 5280 assigns two-digit years to 1950 through 2049.
        (short + if short < 50 { 2000 } else { 1900 }, rest)
    } else {
        let (digits, rest) = fields.optional(GENERALIZED)?.split_at_checked(4)?;
        (number(digits)?, rest)
    };
    let [clock @ .., b'Z'] = rest else {
        return None;
    };
    let (pairs, []) = clock.as_chunks::<2>() else {
        return None;
    };
    instant(year, pairs.try_into().ok()?)
}

/// Converts decimal month, day, hour, minute and second pairs in UTC.
pub(in super::super) fn instant(year: u64, pairs: &[[u8; 2]; 5]) -> Option<u64> {
    let [month, day, hour, minute, second] = pairs;
    let (month, day) = (number(month)?, number(day)?);
    let (hour, minute, second) = (number(hour)?, number(minute)?, number(second)?);
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(days(year, month, day)? * DAY + hour * 3600 + minute * 60 + second)
}

pub(in super::super) fn number(digits: &[u8]) -> Option<u64> {
    digits.iter().try_fold(0, |value, digit| {
        digit
            .is_ascii_digit()
            .then(|| value * 10 + u64::from(digit - b'0'))
    })
}

/// Days from the Unix epoch. Earlier dates have no use here and are refused.
fn days(year: u64, month: u64, day: u64) -> Option<u64> {
    let leap = |year: u64| {
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    };
    let february = if leap(year) { 29 } else { 28 };
    let months = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let index = usize::try_from(month.checked_sub(1)?).ok()?;
    if year < 1970 || !(1..=*months.get(index)?).contains(&day) {
        return None;
    }
    let past = |year: u64| year * 365 + year / 4 - year / 100 + year / 400;
    let whole = past(year - 1) - past(1969);
    Some(whole + months[..index].iter().sum::<u64>() + day - 1)
}

#[cfg(test)]
mod tests;
