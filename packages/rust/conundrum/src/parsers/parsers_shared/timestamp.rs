use std::fmt::Display;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::{Parser, ascii::digit1, combinator::opt, error::ContextError, stream::Stream};

use crate::lang::runtime::{
    state::conundrum_error_variant::ConundrumModalResult,
    traits::{
        conundrum_input::{ArcState, ConundrumInput},
        html_js_component_result::HtmlJsComponentResult,
    },
};

/// If only 2 components are passed, as in `[My link](video:myId@4:30)`, it is
/// assumed to be minutes and seconds. If three components are passed, it will
/// be applied as `minutes:seconds:hours`
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Timestamp {
    pub min: i32,
    pub hours: Option<i32>,
    pub sec: i32,
}

impl Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(hours) = self.hours {
            write!(f, "{}-{}-{}", hours, self.min, self.sec)
        } else {
            write!(f, "{}-{}", self.min, self.sec)
        }
    }
}

pub fn timestamp<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<Timestamp> {
    let start = input.input.checkpoint();

    let hours = digit1.parse_to::<i32>().parse_next(input).inspect_err(|_| {
                                              input.input.reset(&start);
                                          })?;

    ':'.parse_next(input).inspect_err(|_| {
                              input.input.reset(&start);
                          })?;
    let min = digit1.parse_to::<i32>().parse_next(input).inspect_err(|_| {
                                            input.input.reset(&start);
                                        })?;

    if let Some(sec) = opt(|nested_input: &mut ConundrumInput<'a>| {
                           let nested_start = nested_input.input.checkpoint();
                           ':'.parse_next(nested_input).inspect_err(|_| {
                                                            nested_input.input.reset(&nested_start);
                                                        })?;
                           digit1.parse_to::<i32>().parse_next(nested_input).inspect_err(|_: &ContextError| {
                                                               nested_input.input.reset(&nested_start);
                                                           })
                       }).parse_next(input)
                         .ok()
                         .flatten()
    {
        Ok(Timestamp { hours: Some(hours),
                       min,
                       sec })
    } else {
        Ok(Timestamp { min: hours,
                       sec: min,
                       hours: None })
    }
}

impl Timestamp {
    /// The time in seconds.
    pub fn total_seconds(&self) -> i64 {
        self.hours.unwrap_or(0) as i64 * 3600 + self.min as i64 * 60 + self.sec as i64
    }

    /// The time as it's written in a link: `m:ss`, or `h:mm:ss` with hours.
    pub fn clock(&self) -> String {
        match self.hours {
            Some(hours) => format!("{}:{:02}:{:02}", hours, self.min, self.sec),
            None => format!("{}:{:02}", self.min, self.sec),
        }
    }
}

impl HtmlJsComponentResult for Timestamp {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(String::from(""))
    }
}
