/// Module: cpos::arch
/// File: arch.rs
/// Author: Chris Gill
/// Purpose: Declare and implement empty base architecture context descriptor struct

// To use error codes for this module, add a line like the following
// use super::error::ERR_BAD_ARCH;

#[derive(Debug,Clone)]
pub struct AcdBase{}
impl AcdBase {pub fn new() -> AcdBase {AcdBase {}}}
