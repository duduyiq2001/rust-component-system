/// Module: return_wrapper
/// File: return_wrapper.rs
/// Author: Chris Gill
/// Purpose: wrapper for return values from main implementing the Termination trait in a
///          way that both writes out an error message to stderr if not Ok(), and returns
///          a general u8 value (rather than just 0 or 1 for Result<T,E>) from the
///          the process to the calling (e.g., shell) environment.

use std::process::ExitCode;
use std::process::Termination;

pub const SUCCESS : u8 = 0;

pub struct ReturnWrapper {
  res: u8
}

impl Termination for ReturnWrapper {
    fn report(self) -> ExitCode {
        if self.res != SUCCESS {
	   eprintln!("Error: {}", self.res)
	}
        ExitCode::from(self.res)
    }
}

impl ReturnWrapper {
  pub fn new (r: Result<(), u8>) -> ReturnWrapper {
     match r {
        Err(err) => {
	   return ReturnWrapper {res: err};
        }
        Ok(_) => {
	   return ReturnWrapper {res: SUCCESS};
        }
      }
   }
}
