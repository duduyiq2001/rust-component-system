/// Module: cpos::task_queue
/// File: task_queue.rs
/// Author: Chris Gill
/// Purpose: declares Generic TaskQueue struct variants and their implementations
use super::arch::AcdBase;
use super::control::CcdBase;
use super::exec::EcdBase;
use super::sched::ScdBase;
use super::task::Task;
use std::collections::VecDeque;

// To use error codes for this module, add further lines like the following
use super::error::CposError;
use super::error::ERR_EMPTY_TASK_QUEUE;

#[derive(Debug)]
pub struct TaskQueue <ACD = AcdBase, ECD = EcdBase, SCD = ScdBase, CCD = CcdBase> {
  task_queue: VecDeque< Task <ACD, ECD, SCD, CCD> >
}

// Implementation for the fully generic TaskQueue
impl<ACD, ECD, SCD, CCD> TaskQueue<ACD, ECD, SCD, CCD> {

  // create a new task queue
  pub fn new() -> TaskQueue<ACD, ECD, SCD, CCD> {
       TaskQueue {task_queue: VecDeque::< Task <ACD, ECD, SCD, CCD> >::new()}
  }

  // Add a task to the task queue
  pub fn add(&mut self, t: Task <ACD, ECD, SCD, CCD>) {
     self.task_queue.push_back(t);
  }

  // Check whether there are tasks in the task queue
  pub fn is_empty(&self) -> bool {
     self.task_queue.is_empty()
  }

  // Get the number of tasks in the task queue
  pub fn len(&self) -> usize {
     self.task_queue.len()
  }
}

// Implementation specialized for the base architecture and scheduling context types
impl<ECD, CCD> TaskQueue<AcdBase, ECD, ScdBase, CCD> {

  pub fn dispatch(&mut self) -> Result<(), CposError> {
     match self.task_queue.pop_front() {
       None => {Err(ERR_EMPTY_TASK_QUEUE)}
       Some(t) => {t.run(); self.task_queue.push_back(t); Ok(())}
     }
  }
}
