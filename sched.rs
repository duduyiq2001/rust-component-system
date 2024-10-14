/// Module: cpos::sched
/// File: sched.rs
/// Author: Chris Gill
/// Purpose: Declare and implement empty base scheduling context descriptor struct

// To use error codes for this module, add a line like the following
// use super::error::ERR_BAD_CONTROL;

#[derive(Debug,Clone)]
pub struct ScdBase{}
impl ScdBase {pub fn new() -> ScdBase {ScdBase {}}}
