//! The words the Todo widget's Task sheet shows: Rust ports of the app's stamps (`dates.ts`) and
//! toasts (`tasks.ts`, `lists.ts`). `src/lib/ipc/fixtures/task-sheet.json` runs the same cases
//! here and in Vitest.

use mnemora_core::local_time;

use crate::when::epoch_day;
use crate::widget_text::{
    TimeFormat, day_text, format_hm, quoted, quoted_title, short_date, weekday_short,
};

/// What it takes to say when something happened: the device's today, zone and time format.
#[derive(Debug, Clone, Copy)]
pub struct Clock<'a> {
    /// `YYYY-MM-DD`.
    pub today: &'a str,
    /// The device's IANA time zone.
    pub zone: &'a str,
    /// The `core.time_format` Setting.
    pub format: TimeFormat,
}

impl Clock<'_> {
    /// The instant's local day, or nothing for a zone or instant that cannot be read.
    fn date(&self, at: i64) -> String {
        local_time::day(at, self.zone).unwrap_or_default()
    }

    fn time(&self, at: i64) -> String {
        local_time::clock(at, self.zone).map_or_else(String::new, |hm| format_hm(&hm, self.format))
    }

    /// `Today`, `Yesterday`, a weekday inside the last week, then `14 Oct` (with the year when it
    /// is not this year): `stampLabel` without the time.
    pub fn day(&self, at: i64) -> String {
        let date = self.date(at);
        match epoch_day(self.today)
            .zip(epoch_day(&date))
            .map(|(today, day)| today - day)
        {
            Some(0) => "Today".to_owned(),
            Some(1) => "Yesterday".to_owned(),
            Some(2..7) => weekday_short(&date).unwrap_or("").to_owned(),
            _ => short_date(&date, self.today),
        }
    }

    /// `Today 09:12`: `stampLabel`.
    pub fn stamp(&self, at: i64) -> String {
        format!("{} {}", self.day(at), self.time(at))
    }

    /// `Today, 5:26 PM`: `commentStamp`.
    pub fn comment(&self, at: i64) -> String {
        format!("{}, {}", self.day(at), self.time(at))
    }

    /// `11 Dec, 12:31`: `createdStamp`.
    pub fn created(&self, at: i64) -> String {
        format!(
            "{}, {}",
            short_date(&self.date(at), self.today),
            self.time(at)
        )
    }
}

/// `Completed “Pay rent”`, with `· next Fri 18 Dec` for a repeating Task.
pub fn completed(title: &str, next: Option<&str>, today: &str) -> String {
    let title = quoted_title(title);
    match next {
        Some(next) => format!("Completed {title} · next {}", day_text(next, today)),
        None => format!("Completed {title}"),
    }
}

/// `Skipped “Pay rent” · next Fri 18 Dec`.
pub fn skipped(title: &str, next: &str, today: &str) -> String {
    format!(
        "Skipped {} · next {}",
        quoted_title(title),
        day_text(next, today)
    )
}

/// `Won’t do “Pay rent”`.
pub fn wont(title: &str) -> String {
    format!("Won’t do {}", quoted_title(title))
}

/// `Deleted “Pay rent”`.
pub fn deleted(title: &str) -> String {
    format!("Deleted {}", quoted_title(title))
}

/// `Moved to “Home”`, or `Moved to the Inbox`.
pub fn moved(list: Option<&str>) -> String {
    match list {
        Some(name) => format!("Moved to {}", quoted(name)),
        None => "Moved to the Inbox".to_owned(),
    }
}
