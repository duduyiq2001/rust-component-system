use std::time::Duration;

pub trait Context {}

pub struct MetaContext {
    pub name: String,
    pub period: Duration,
    pub execution_time: Duration,
}

impl Context for MetaContext {}
