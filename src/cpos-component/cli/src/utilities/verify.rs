use errors::CposParsingError;
use syn::parse_str;
use syn::Type;

/// Verifies whether the given string is a valid Rust type.
/// Does not include user defined types which is more complex
/// Returns Ok(Type) if valid, Err(String) with an error message if not.
fn verify_rust_type(type_str: &str) -> Result<Type, CposParsingError {
    parse_str::<Type>(type_str).map_err(|err| CposParsingError::InvalidTypeError{details:format!("Invalid Rust type: {}", err)})
}
