/// Module: cpos::task
/// File: task.rs
/// Author: Chris Gill
/// Purpose: declares Generic Task struct variants and their implementations
use super::arch::AcdBase;
use super::exec::EcdBase;
use super::sched::ScdBase;
use super::control::CcdBase;

// To use error codes for this module, add a line like the following
// use super::error::ERR_BAD_TASK;

// Generic task struct parameterized with four different context descriptors
// Suppress dead code warnings so simple uses can rely on derived implementations only.
#[allow(dead_code)]
#[derive(Debug,Clone)]
pub struct Task <ACD = AcdBase, ECD = EcdBase, SCD = ScdBase, CCD = CcdBase> {
  task_id: usize,
  architecture_context_descriptor: ACD,
  execution_context_descriptor: ECD,
  scheduling_context_descriptor: SCD,
  control_context_descriptor: CCD
}

// An atomic counter to assign consecutive Task identifiers
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
pub static NEXT_TASK_ID: AtomicUsize = AtomicUsize::new(0);

// Implementation specialized for the base architecture and scheduling context types
impl<ECD, CCD> Task<AcdBase, ECD, ScdBase, CCD> {

  // create a new Task using the context descriptors
  pub fn new(a: AcdBase, e: ECD, s: ScdBase, c: CCD) ->
      Task<AcdBase, ECD, ScdBase, CCD> {

      let tid = NEXT_TASK_ID.fetch_add(1, Ordering::SeqCst); // strict barrier ordering
      Task {  task_id: tid,
              architecture_context_descriptor: a,
              execution_context_descriptor: e,
              scheduling_context_descriptor: s,
              control_context_descriptor: c
      }
  }

  // run the task - TBD generalize this using a pluggable closure
  pub fn run (&self) {
     println!("running task {}", self.task_id);
  }
}
