//! What made an AI change, as the change log keeps it after `ai:` or `next:` in a record's source:
//! a Run of a Conversation, a kept Reflection, or a So far (which is not kept). One type writes
//! and reads the string, so no caller builds one by hand.

use serde::{Deserialize, Serialize};
use specta::Type;

use mnemora_core::local_time::{is_day, is_time};

use crate::types::ReflectionKind;

/// What made a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Origin {
    /// A Run answering a question of a Conversation.
    Run {
        /// The Conversation.
        conversation: String,
        /// The question the Run answers.
        run: String,
    },
    /// A kept Reflection.
    Reflection {
        /// Its span.
        period: ReflectionKind,
        /// Its first day, `YYYY-MM-DD`.
        start: String,
    },
    /// A So far, which is not kept: the period and the local time it was written as of.
    SoFar {
        /// Its span.
        period: ReflectionKind,
        /// Its first day, `YYYY-MM-DD`.
        start: String,
        /// The local time, `HH:MM`; absent on one written by an older build.
        at: Option<String>,
    },
}

impl Origin {
    /// The origin of a Run answering question `run` of `conversation`.
    pub fn run(conversation: &str, run: &str) -> Self {
        Self::Run {
            conversation: conversation.to_owned(),
            run: run.to_owned(),
        }
    }

    /// The origin as stored: `run/<conversation>/<run>`, `reflection/<period>/<start>` or
    /// `sofar/<period>/<start>@<HH:MM>`.
    pub fn format(&self) -> String {
        match self {
            Self::Run { conversation, run } => format!("run/{conversation}/{run}"),
            Self::Reflection { period, start } => {
                format!("reflection/{}/{start}", period.as_str())
            }
            Self::SoFar {
                period,
                start,
                at: Some(at),
            } => format!("sofar/{}/{start}@{at}", period.as_str()),
            Self::SoFar {
                period,
                start,
                at: None,
            } => format!("sofar/{}/{start}", period.as_str()),
        }
    }

    /// Reads a stored origin; none when it is not one this build writes.
    pub fn parse(text: &str) -> Option<Self> {
        let (head, rest) = text.split_once('/')?;
        match head {
            "run" => {
                let (conversation, run) = rest.split_once('/')?;
                (!conversation.is_empty() && !run.is_empty()).then(|| Self::Run {
                    conversation: conversation.to_owned(),
                    run: run.to_owned(),
                })
            }
            "reflection" => {
                let (period, start) = rest.split_once('/')?;
                Some(Self::Reflection {
                    period: ReflectionKind::parse(period)?,
                    start: day(start)?,
                })
            }
            "sofar" => {
                let (period, tail) = rest.split_once('/')?;
                // A time follows an `@`; an older build wrote it after a slash.
                let (start, at) = tail
                    .split_once(['@', '/'])
                    .map_or((tail, None), |(start, at)| (start, Some(at)));
                Some(Self::SoFar {
                    period: ReflectionKind::parse(period)?,
                    start: day(start)?,
                    at: at.filter(|at| is_time(at)).map(str::to_owned),
                })
            }
            _ => None,
        }
    }
}

fn day(text: &str) -> Option<String> {
    is_day(text).then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_origin_reads_back_as_written() {
        for origin in [
            Origin::Run {
                conversation: "c1".into(),
                run: "q1".into(),
            },
            Origin::Reflection {
                period: ReflectionKind::Week,
                start: "2026-12-14".into(),
            },
            Origin::SoFar {
                period: ReflectionKind::Day,
                start: "2026-12-16".into(),
                at: Some("14:05".into()),
            },
            Origin::SoFar {
                period: ReflectionKind::Month,
                start: "2026-12-01".into(),
                at: None,
            },
        ] {
            assert_eq!(Origin::parse(&origin.format()), Some(origin));
        }
    }

    #[test]
    fn what_is_not_an_origin_is_not_read() {
        for text in [
            "",
            "run/c1",
            "reflection/year/2026-01-01",
            "reflection/day/soon",
            "elsewhere/x/y",
        ] {
            assert_eq!(Origin::parse(text), None, "{text}");
        }
    }

    #[test]
    fn a_time_after_a_slash_from_an_older_build_is_read() {
        assert_eq!(
            Origin::parse("sofar/day/2026-12-16/14:05"),
            Some(Origin::SoFar {
                period: ReflectionKind::Day,
                start: "2026-12-16".into(),
                at: Some("14:05".into())
            })
        );
    }
}
