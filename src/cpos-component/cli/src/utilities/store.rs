// listing different types of component to generate
use std::collections::HashMap;
enum CompType {
    ACTIVE,
    PASSIVE,
}

struct component_gen_store {
    name: String,
    comp_type: CompType,
    attr_list: HashMap<String, String>,     // mapping name to type
    dataport_list: HashMap<String, String>, // mapping name to template(filled)
    procedurecall_list: HashMap<String, String>, // mapping name to template(filled)
}
