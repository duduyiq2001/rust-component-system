/// Module: cpos
/// File: error.rs
/// Authors: Chris Gill and Lydia Klaus
/// Purpose: enumerates error codes and declares error struct instances for each scope,
///          encapsulating error values and messages along the lines of Qt4 etc.

pub enum CposErrorValue {
   // main function
   Success, // Save 0 for success so all the others are non-zero error codes
   BadCommandLine,
   BadNumTasks,
   BadNumRuns,

   // arch module
   BadArch,
   
   // control module
   BadControl,
   
   // exec module
   BadExec,
   
   // sched module
   BadSched,
   
   // task module
   BadTask,
   
   // task_queue module
   BadTaskQueue,
   EmptyTaskQueue
}

pub struct CposError<'a> {
  pub value: CposErrorValue,
  pub message: &'a str
}

// error struct instances for the main function
pub const ERR_BAD_COMMAND_LINE: CposError = CposError {
  value: CposErrorValue::BadCommandLine,
  message: "Badly formed command line"
};
pub const ERR_BAD_NUM_TASKS: CposError = CposError {
  value: CposErrorValue::BadNumTasks,
  message: "Invalid number of tasks"
};
pub const ERR_BAD_NUM_RUNS: CposError = CposError {
  value: CposErrorValue::BadNumRuns,
  message: "Invalid number of runs"
};

// error struct instances for the arch module
pub const ERR_BAD_ARCH: CposError = CposError {
  value: CposErrorValue::BadArch,
  message: "Invalid architecture context"
};

// error struct instances for the control module
pub const ERR_BAD_CONTROL: CposError = CposError {
  value: CposErrorValue::BadControl,
  message: "Invalid control context"
};

// error struct instances for the exec module
pub const ERR_BAD_EXEC: CposError = CposError {
  value: CposErrorValue::BadExec,
  message: "Invalid execution context"
};

// error struct instances for the sched module
pub const ERR_BAD_SCHED: CposError = CposError {
  value: CposErrorValue::BadSched,
  message: "Invalid scheduling context"
};

// error struct instances for the task module
pub const ERR_BAD_TASK: CposError = CposError {
  value: CposErrorValue::BadTask,
  message: "Invalid task"
};

// error struct instances for the task_queue module
pub const ERR_BAD_TASK_QUEUE: CposError = CposError {
  value: CposErrorValue::BadTaskQueue,
  message: "Invalid task queue"
};
pub const ERR_EMPTY_TASK_QUEUE: CposError = CposError {
  value: CposErrorValue::EmptyTaskQueue,
  message: "Empty task queue"
};

