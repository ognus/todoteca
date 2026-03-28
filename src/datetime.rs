use time::format_description::FormatItem;
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{OffsetDateTime, UtcOffset, error};

const PRETTY_FORMAT: &[FormatItem<'_>] = format_description!(
    "[day] [month repr:short] [year] [hour repr:12 padding:none]:[minute] [period case:lower]"
);

const SHORT_RFC3339: &[FormatItem<'_>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]Z");

pub fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

pub fn to_local(datetime: OffsetDateTime) -> Result<OffsetDateTime, error::IndeterminateOffset> {
    let offset = UtcOffset::current_local_offset()?;
    Ok(datetime.to_offset(offset))
}

pub fn parse(datetime: &str) -> Result<OffsetDateTime, error::Parse> {
    OffsetDateTime::parse(datetime, &Rfc3339)
}

pub fn to_string(datetime: OffsetDateTime) -> Result<String, error::Format> {
    datetime.format(&SHORT_RFC3339)
}

pub fn to_pretty_string(datetime: OffsetDateTime) -> Result<String, error::Format> {
    datetime.format(&PRETTY_FORMAT)
}
