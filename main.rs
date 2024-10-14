/// Module: top level crate
/// File: main.rs
/// Author: Chris Gill
/// Purpose: main function for testing key modules

use std::env;
pub mod cpos;
use cpos::arch::AcdBase;
use cpos::exec::EcdBase;
use cpos::sched::ScdBase;
use cpos::control::CcdBase;
use cpos::task::Task;
use cpos::task_queue::TaskQueue;
use cpos::return_wrapper::ReturnWrapper;

// constants for this program
const REQUIRED_ARGS: usize = 3;
const PROGRAM_NAME_INDEX: usize = 0;
const TASKS_INDEX: usize = 1;
const RUNS_INDEX: usize = 2;

// To use error codes in the main function, add further lines like the following
use cpos::error::ERR_BAD_COMMAND_LINE;
use cpos::error::ERR_BAD_NUM_TASKS;
use cpos::error::ERR_BAD_NUM_RUNS;

// Test out the context descriptor, task, and task queue structs and implementations
fn main() -> ReturnWrapper {

    let mut inargs = Vec::new();
    for arg in env::args() {
      inargs.push(arg);
    }

    if inargs.len() != REQUIRED_ARGS {
        println!("{}", ERR_BAD_COMMAND_LINE.message);
        println!("usage: {} <tasks> <runs>", inargs[PROGRAM_NAME_INDEX]);
	return ReturnWrapper::new(Err(ERR_BAD_COMMAND_LINE.value as u8));
    }

    let tasks;
    match inargs[TASKS_INDEX].parse::<usize>() {
                Err(_err) => {
		    println!("{}", ERR_BAD_NUM_TASKS.message);
		    println!("{} is not a usize", inargs[TASKS_INDEX]);
                    println!("usage: {} <tasks> <runs>", inargs[PROGRAM_NAME_INDEX]);
	            return ReturnWrapper::new(Err(ERR_BAD_NUM_TASKS.value as u8));
		}
                Ok (num) => { 
                   tasks = num;
                }
    }
    
    let runs;
    match inargs[RUNS_INDEX].parse::<usize>() {
                Err(_err) => {
		    println!("{}", ERR_BAD_NUM_RUNS.message);
		    println!("{} is not a usize", inargs[RUNS_INDEX]);
                    println!("usage: {} <tasks> <runs>", inargs[PROGRAM_NAME_INDEX]);
	            return ReturnWrapper::new(Err(ERR_BAD_NUM_RUNS.value as u8));
		}
                Ok (num) => { 
                   runs = num;
                }
    }
        
    // create context descriptors
    let acd = AcdBase::new();
    let ecd = EcdBase::new();
    let scd = ScdBase::new();
    let ccd = CcdBase::new();

    // create the task queue and add the tasks to it
    let mut tq = TaskQueue::new(); // let Rust figure out the instantiation
    for _i in 0..tasks {
        tq.add(Task::<AcdBase, EcdBase, ScdBase, CcdBase>::new(acd.clone(),
	                                                       ecd.clone(),
                                                               scd.clone(),
							       ccd.clone()));
    }

    if tq.is_empty() {
      println!("task queue tq {:?} is empty", tq);
      
      // test dispatch error handling
      if let Err(err) = tq.dispatch() {
	let erv = err.value as u8;
        println!("dispatch on empty task queue failed with error {}", &erv);
	println!("{}", err.message);
	return ReturnWrapper::new(Err(erv));
      }
  
    }
    else {
      println!("task queue tq {:?} is not empty", tq);

      // dispatch all tasks repeatedly
      println!("running {} tasks {} times", tasks, runs);
      let mut j = 0;
      while runs == 0 || j < runs { // run forever (or until Ctrl-C) if runs is 0
        j += 1;
        for _k in 0..tq.len() {
          if let Err(err) = tq.dispatch() {
	      let erv = err.value as u8;
	      println!("dispatch failed with code {}", &erv);
	      println!("{}", err.message);
	      return ReturnWrapper::new(Err(erv));
	  }
        }
      }
    }
    ReturnWrapper::new(Ok(()))
}
