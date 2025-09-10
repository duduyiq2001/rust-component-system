use std::{default, usize};

use crate::libs::{component::BasicComponent::BasicComponent, faucet::BasicFaucet::BasicFaucet};

/**
 * Procedure Call is implemented as an abstraction over a bidirectional dataport,
 * in which:
 *  1. the requestor component makes a request through a stub function
 *  2. each stub function makes it call the Procedure call Manager, sending over the
 *  function index and an array storing the parameters
 *  3. the Procedure call Manager takes the request to the server side Client Handler
 *  4. The client handler parses the request and execute the procedure
 *  5. The client handler returns the result to the requestor
 */
use super::MultiSlotPort::{MultiSlotPort, MultiSlotPortReader, MultiSlotPortWriter};

// enum CallArgs {
//     // For example, a procedure to add two numbers.
//     Add { a: i32, b: i32 },
//     // Another procedure to greet a user.
//     Greet { name: String },
//     // More procedures can be added here.
//     None, IS_REQUIRED !!!!!! for initial values
// }
// marker traits
/**
 * defined by server class
 */

pub trait CallArgs: Clone + Default {}
// // The result of a procedure call can be defined using another enum.
// enum ProcedureResult {
//     Sum(Result<i32,u8>),
//     Greeting(Result<String, u8>),
//     // If a procedure doesn't produce a result, you might have a unit variant.
//     None, IS_REQUIRED !!!!!! for initial values
//
// }

pub trait ReturnArgs: Clone + Default {}

// type MultiSlotPort\Id = u32;
// type PortWritterMapping = DashMap<DataPortId, MultiSlotPortWriter>;
/**
 * one stub Manager only for one server
 */
pub struct StubManager<T: CallArgs, R: ReturnArgs> {
    pub writechannel: MultiSlotPortWriter<T>,
    pub readchannel: MultiSlotPortReader<R>,
}

pub trait StubManagerTrait<T: CallArgs, R: ReturnArgs> {
    fn dispatch(&self, call_args: T) -> R;
}

impl<T: CallArgs, R: ReturnArgs> StubManager<T, R> {
    pub fn new(args_port: &MultiSlotPort<T>, result_port: &MultiSlotPort<R>) -> Self {
        Self {
            writechannel: args_port.writer(),
            readchannel: result_port.reader(),
        }
    }
}

// type PortReaderMapping = DashMap<MultiSlotPort\Id, MultiSlotPort\Reader>;
/**
 * client handler might need to listen to more than one client
 */
#[derive(Default)]
pub struct ClientHandler<T: CallArgs, R: ReturnArgs> {
    pub readchannels: Vec<MultiSlotPortReader<T>>,
    pub writechannels: Vec<MultiSlotPortWriter<R>>,
    pub idx: usize,
}

/**
* listen should check all dataport connections.
* which calls the according handler
*


*
*/
pub trait ClientHandlerTrait<T: CallArgs, R: ReturnArgs, C: BasicComponent> {
    fn handle(&self, reader: usize, writer: usize, parent: &mut C);
}
pub trait ClientListenerTrait<T: CallArgs, R: ReturnArgs> {
    /**
     * multiplexing over all readchannels,
     * call handles on ready channels specifically
     */
    // idea: can also implement asynchronous dataport handling
    // combined with queuing
    // // Create the channel (multiple producers, single consumer)
    // let (tx, rx) = mpsc::channel();
    // needs more advanced dataport : asyncdataport?
    fn listen<F, C>(&mut self, handler: F, parent: &mut C)
    where
        F: FnMut(&Self, usize, usize, &mut C),
        C: BasicComponent;
}

/**
 *
 */
impl<T: CallArgs, R: ReturnArgs> ClientHandler<T, R> {
    pub fn new() -> Self {
        Self {
            readchannels: Vec::<MultiSlotPortReader<T>>::new(),
            writechannels: Vec::<MultiSlotPortWriter<R>>::new(),
            idx: 0,
        }
    }
    /**
     * append a new pair of connections
     */
    fn add_connection(&mut self, args_port: &MultiSlotPort<T>, result_port: &MultiSlotPort<R>) {
        self.writechannels.push(result_port.writer());
        self.readchannels.push(args_port.reader());
    }
}

impl<T: CallArgs, R: ReturnArgs> ClientListenerTrait<T, R> for ClientHandler<T, R> {
    fn listen<F, C>(&mut self, mut handler: F, parent: &mut C)
    where
        F: FnMut(&Self, usize, usize, &mut C),
        C: BasicComponent,
    {
        let n = self.readchannels.len();
        if n == 0 {
            return;
        }

        // Start at self.idx and iterate through all channels.
        let mut checked = 0;
        let mut idx: usize = self.idx;
        while checked < n {
            if self.readchannels[idx].is_ready() {
                eprintln!("handling request at index {}", idx);
                handler(self, idx, idx, parent);
            }
            idx = (idx + 1) % n;
            checked += 1;
        }

        // For next call, advance the starting index by 1.
        self.idx = (self.idx + 1) % n;
    }
}

// old implementation
// fn listen<F, C>(&mut self, mut handler: F, parent: &mut C)
//     where
//         F: FnMut(&mut Self, usize, usize, &mut C),
//         C: BasicComponent,
//     {
//         let mut idx: usize = 0;
//         let length: usize = self.readchannels.len();
//         loop {
//             // move to next
//             idx = (idx + 1) % length;
//             if self.readchannels[idx].is_ready() {
//                 println!("handling request {idx}");
//                 handler(self, idx, idx, parent);
//             }
//         }
//     }
/**
 * default clientHandler implementation
 */

/**
 * function to create both stub manager and client handler,
 * factory pattern :: client connection factory
 */

pub fn create_new_manager<T: CallArgs, R: ReturnArgs>(
    handler: &mut ClientHandler<T, R>,
    parameter_port: &MultiSlotPort<T>,
    result_port: &MultiSlotPort<R>,
) -> StubManager<T, R> {
    // register new connections
    handler.add_connection(&parameter_port, &result_port);
    // create manager
    StubManager::<T, R>::new(parameter_port, result_port)
}
