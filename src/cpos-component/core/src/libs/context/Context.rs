use std::time::Duration;

pub trait Context {}

pub trait PeriodContext: Context {
    fn period(&self) -> Duration;
}
