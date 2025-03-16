use std::convert::TryInto;

pub fn string_to_fixed_array(s: &str) -> [char; 30] {
    // Convert the string into a vector of chars.
    let mut chars: Vec<char> = s.chars().collect();
    // Resize the vector to length 30.
    if chars.len() < 30 {
        // Fill with spaces if too short.
        chars.resize(30, ' ');
    } else {
        // Truncate if too long.
        chars.truncate(30);
    }
    // Convert the Vec<char> into a fixed array.
    // This should succeed because we ensured length is exactly 30.
    chars.try_into().expect("Vector has exactly 30 elements")
}
