use utilities::{verify::verify_rust_type, store::{component_gen_store,CompType }}
// parser for generating a new component
fn component_gen_command(name:String){
// Define CLI interface using Clap.
    let matches = App::new("Component Generator")
        .version("0.1")
        .subcommand(
            SubCommand::with_name("add")
                .about("choose from attribute, dataport, faucet")
                .arg(
                    Arg::with_name("type")
                        .help("The type of item to generate ()")
                        .required(true)
                        .index(1),
                )
                .arg(
                    Arg::with_name("name")
                        .help("The name of the component")
                        .required(true)
                        .index(2),
                ),
        )
        .get_matches();
    

} 