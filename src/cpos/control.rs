/// Module: cpos::control
/// File: control.rs
/// Author: Chris Gill
/// Purpose: Declare and implement empty base control context descriptor struct

// To use error codes for this module, add a line like the following
// use super::error::ERR_BAD_CONTROL;

#[derive(Debug,Clone)]
pub struct CcdBase{}
impl CcdBase {pub fn new() -> CcdBase {CcdBase {}}}
