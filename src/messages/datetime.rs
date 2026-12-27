//! Conversions for date and time fields

pub(crate) fn parse_year(data: u16) -> Option<u16> {
    match data {
        0 => None,
        _ => Some(data),
    }
}

pub(crate) fn parse_month(data: u8) -> Option<u8> {
    match data {
        0 => None,
        _ => Some(data),
    }
}

pub(crate) fn parse_day(data: u8) -> Option<u8> {
    match data {
        0 => None,
        _ => Some(data),
    }
}

/// Converts either a minute or a second
pub(crate) fn parse_minsec(data: u8) -> Option<u8> {
    match data {
        60 => None,
        _ => Some(data),
    }
}
