use std::convert::TryInto;

pub fn string_to_fixed_array(s: &str) -> [char; 50] {
    // Convert the string into a vector of chars.
    let mut chars: Vec<char> = s.chars().collect();
    // Resize the vector to length 50.
    if chars.len() < 50 {
        // Fill with spaces if too short.
        chars.resize(50, ' ');
    } else {
        // Truncate if too long.
        chars.truncate(50);
    }
    // Convert the Vec<char> into a fixed array.
    // This should succeed because we ensured length is exactly 50.
    chars.try_into().expect("Vector has exactly 50 elements")
}
